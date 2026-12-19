import CryptoKit
import Foundation
import LocalAuthentication
import Security

// Only the Secure Enclave can restore the opaque key representation. Using the
// private key requires the fingers enrolled when this binding was created.
private struct Binding: Codable {
    let version: Int
    let deviceKey: Data
    let encapsulatedKey: Data
    let ciphertext: Data

    static let suite = HPKE.Ciphersuite.P256_SHA256_AES_GCM_256
    enum Failure: Error { case invalid }

    static func seal(_ key: Data, info: Data, context: LAContext) throws -> Binding {
        guard key.count == 32, let access = SecAccessControlCreateWithFlags(
            nil, kSecAttrAccessibleWhenUnlockedThisDeviceOnly,
            [.privateKeyUsage, .biometryCurrentSet], nil
        ) else { throw Failure.invalid }
        let device = try SecureEnclave.P256.KeyAgreement.PrivateKey(
            accessControl: access, authenticationContext: context)
        var sender = try HPKE.Sender(recipientKey: device.publicKey, ciphersuite: suite, info: info)
        return Binding(version: 1, deviceKey: device.dataRepresentation,
                       encapsulatedKey: sender.encapsulatedKey, ciphertext: try sender.seal(key))
    }

    func open(info: Data, context: LAContext) throws -> Data {
        guard version == 1, !deviceKey.isEmpty, encapsulatedKey.count == 65,
              ciphertext.count == 48 else { throw Failure.invalid }
        let device = try SecureEnclave.P256.KeyAgreement.PrivateKey(
            dataRepresentation: deviceKey, authenticationContext: context)
        var recipient = try HPKE.Recipient(privateKey: device, ciphersuite: Self.suite,
                                          info: info, encapsulatedKey: encapsulatedKey)
        return try recipient.open(ciphertext)
    }
}

// In-process interface. Probe (0) never requests authentication. Enrollment (1)
// and unlock (2) use a fresh context and never pass keys through a shell or pipe.
@_cdecl("itop_touch_id")
public func touchID(_ operation: Int32, _ id: UnsafePointer<UInt8>?,
                    _ input: UnsafePointer<UInt8>?, _ size: Int32,
                    _ output: UnsafeMutablePointer<UInt8>?, _ capacity: Int32) -> Int32 {
    autoreleasepool {
        let context = LAContext()
        defer { context.invalidate() }
        guard SecureEnclave.isAvailable,
              context.canEvaluatePolicy(.deviceOwnerAuthenticationWithBiometrics, error: nil),
              context.biometryType == .touchID else { return -1 }
        if operation == 0 { return 0 }
        guard operation == 1 || operation == 2, let id, let input, let output,
              size > 0, size <= 8192 else { return -1 }
        context.localizedFallbackTitle = ""
        context.localizedReason = operation == 1
            ? "Touch ID für IT-Organizer Pro einrichten" : "IT-Organizer Pro entsperren"
        let info = Data("de.stickelbroeck.it-organizer.touch-id.v1".utf8) + Data(bytes: id, count: 16)
        var bytes = Data(bytes: input, count: Int(size))
        defer { bytes.resetBytes(in: bytes.indices) }
        let timeout = DispatchWorkItem { context.invalidate() }
        DispatchQueue.global().asyncAfter(deadline: .now() + 80, execute: timeout)
        defer { timeout.cancel() }
        do {
            var result: Data
            if operation == 1 {
                let binding = try Binding.seal(bytes, info: info, context: context)
                // Require a successful biometric round trip before committing the binding.
                var test = try binding.open(info: info, context: context)
                defer { test.resetBytes(in: test.indices) }
                guard test == bytes else { return -1 }
                result = try JSONEncoder().encode(binding)
            } else {
                let binding = try JSONDecoder().decode(Binding.self, from: bytes)
                result = try binding.open(info: info, context: context)
            }
            defer { result.resetBytes(in: result.indices) }
            guard result.count <= capacity else { return -1 }
            result.copyBytes(to: output, count: result.count)
            return Int32(result.count)
        } catch { return -1 }
    }
}
