// Device-only wrapping key. Biometry enrollment changes invalidate the item.
#import <Foundation/Foundation.h>
#import <LocalAuthentication/LocalAuthentication.h>
#import <Security/Security.h>

int main(int argc, char **argv) {
    @autoreleasepool {
        if (argc != 3 || strlen(argv[2]) != 32) return 1;
        NSMutableDictionary *query = [@{
            (__bridge id)kSecClass: (__bridge id)kSecClassGenericPassword,
            (__bridge id)kSecAttrService: @"de.stickelbroeck.it-organizer.unlock",
            (__bridge id)kSecAttrAccount: [NSString stringWithUTF8String:argv[2]],
            (__bridge id)kSecUseDataProtectionKeychain: @YES
        } mutableCopy];
        if (!strcmp(argv[1], "clear")) {
            OSStatus status = SecItemDelete((__bridge CFDictionaryRef)query);
            return (status == errSecSuccess || status == errSecItemNotFound) ? 0 : 1;
        }
        LAContext *context = [[LAContext alloc] init];
        context.localizedReason = @"IT-Organizer Pro entsperren";
        context.localizedFallbackTitle = @"";
        if (![context canEvaluatePolicy:LAPolicyDeviceOwnerAuthenticationWithBiometrics error:nil]) return 2;
        query[(__bridge id)kSecUseAuthenticationContext] = context;
        if (!strcmp(argv[1], "store")) {
            NSData *encoded = [[NSFileHandle fileHandleWithStandardInput] readDataToEndOfFile];
            NSData *key = [[NSData alloc] initWithBase64EncodedData:encoded options:0];
            if (key.length != 32) return 3;
            dispatch_semaphore_t done = dispatch_semaphore_create(0);
            __block BOOL accepted = NO;
            [context evaluatePolicy:LAPolicyDeviceOwnerAuthenticationWithBiometrics
                    localizedReason:@"IT-Organizer Pro für Touch ID einrichten"
                              reply:^(BOOL success, NSError *error) { accepted = success; dispatch_semaphore_signal(done); }];
            if (dispatch_semaphore_wait(done, dispatch_time(DISPATCH_TIME_NOW, 80 * NSEC_PER_SEC)) || !accepted) return 4;
            SecAccessControlRef access = SecAccessControlCreateWithFlags(NULL,
                kSecAttrAccessibleWhenUnlockedThisDeviceOnly, kSecAccessControlBiometryCurrentSet, NULL);
            if (!access) return 5;
            query[(__bridge id)kSecAttrAccessControl] = CFBridgingRelease(access);
            query[(__bridge id)kSecValueData] = key;
            return SecItemAdd((__bridge CFDictionaryRef)query, NULL) == errSecSuccess ? 0 : 6;
        }
        if (strcmp(argv[1], "lookup")) return 7;
        query[(__bridge id)kSecReturnData] = @YES;
        CFTypeRef result = NULL;
        if (SecItemCopyMatching((__bridge CFDictionaryRef)query, &result) != errSecSuccess) return 8;
        NSData *key = CFBridgingRelease(result);
        if (key.length != 32) return 9;
        [[NSFileHandle fileHandleWithStandardOutput] writeData:[key base64EncodedDataWithOptions:0]];
        return 0;
    }
}
