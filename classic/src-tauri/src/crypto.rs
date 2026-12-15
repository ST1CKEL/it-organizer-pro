//! A stable, bounded password KDF policy for files exchanged across machines.
use age::secrecy::SecretString;
use std::sync::Mutex;
use zeroize::Zeroizing;

const WRITE_WORK_FACTOR: u8 = 18;
const MAX_READ_WORK_FACTOR: u8 = 20;
// scrypt uses about 256 MiB for new files and at most 1 GiB on import (r = 8).
// The legacy 0.3.1 algorithm can select factor 20 on the development machine.
// Serialize expensive work so concurrent dialogs cannot multiply that memory cost.
static PASSWORD_WORK: Mutex<()> = Mutex::new(());

pub fn encrypt_password(plain: &[u8], password: &str) -> Result<Vec<u8>, String> {
    if password.is_empty() || password.len() > 4096 {
        return Err("Passphrase ist leer oder überschreitet 4096 UTF-8-Bytes.".into());
    }
    let _work = PASSWORD_WORK
        .lock()
        .map_err(|_| "Verschlüsselung ist blockiert")?;
    let mut recipient = age::scrypt::Recipient::new(SecretString::from(password.to_owned()));
    recipient.set_work_factor(WRITE_WORK_FACTOR);
    age::encrypt(&recipient, plain).map_err(|_| "Datei konnte nicht verschlüsselt werden.".into())
}

pub fn decrypt_password(bytes: &[u8], password: &str) -> Result<Zeroizing<Vec<u8>>, String> {
    if password.is_empty() || password.len() > 4096 {
        return Err("Passphrase ist leer oder überschreitet 4096 UTF-8-Bytes.".into());
    }
    let _work = PASSWORD_WORK
        .lock()
        .map_err(|_| "Entschlüsselung ist blockiert")?;
    let mut identity = age::scrypt::Identity::new(SecretString::from(password.to_owned()));
    identity.set_max_work_factor(MAX_READ_WORK_FACTOR);
    age::decrypt(&identity, bytes).map(Zeroizing::new).map_err(|error| match error {
        age::DecryptError::ExcessiveWork { .. } => "Die Datei verlangt zu viel Arbeitsspeicher für die sichere Entschlüsselung. Unterstützt werden age-scrypt-Arbeitsfaktoren bis 20. Die Datei muss vor dem Import auf dem ursprünglichen System kontrolliert mit einem kleineren Arbeitsfaktor neu verschlüsselt werden.".into(),
        _ => "Passphrase falsch, Datei beschädigt oder nicht unterstütztes Verschlüsselungsformat.".into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excessive_work_header_is_rejected_without_executing_the_kdf() {
        // Valid age stanza structure with an intentionally excessive work factor.
        // The authentication body need not be valid: the limit must reject before scrypt.
        let input = b"age-encryption.org/v1\n-> scrypt rF0/NwblUHHTpgQgRpe5CQ 30\nqW9eVsT0NVb/Vswtw8kPIxUnaYmm9Px1dYmq2+4+qZA\n--- 38TpQMxQRRNMfmYYpBX6DDrPx4/QY5UmJnhPyVoX/cw\n\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0";
        let error = decrypt_password(input, "test-resource-boundary").unwrap_err();
        assert!(error.contains("Arbeitsfaktoren bis 20"), "{error}");
    }

    #[test]
    fn new_files_use_fixed_portable_work_factor_and_roundtrip() {
        let encrypted = encrypt_password(b"bounded fixture", "test-portable-work-factor").unwrap();
        let header = String::from_utf8_lossy(&encrypted[..encrypted.len().min(180)]);
        assert!(header
            .lines()
            .any(|line| line.starts_with("-> scrypt ") && line.ends_with(" 18")));
        assert_eq!(
            decrypt_password(&encrypted, "test-portable-work-factor")
                .unwrap()
                .as_slice(),
            b"bounded fixture"
        );
    }
}
