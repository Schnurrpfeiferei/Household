import Foundation
import Security

/// The core's secrets, kept in the iOS Keychain.
final class KeychainStore: SecureStore, @unchecked Sendable {
    private let service = "com.schnurrpfeiferei.household"

    private func query(_ key: String) -> [String: Any] {
        [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: key,
        ]
    }

    private func failure(_ status: OSStatus) -> SecureStoreError {
        .Failed(reason: "keychain status \(status)")
    }

    func get(key: String) throws -> String? {
        var request = query(key)
        request[kSecReturnData as String] = true
        request[kSecMatchLimit as String] = kSecMatchLimitOne
        var result: CFTypeRef?
        let status = SecItemCopyMatching(request as CFDictionary, &result)
        if status == errSecItemNotFound { return nil }
        guard status == errSecSuccess, let data = result as? Data else { throw failure(status) }
        return String(data: data, encoding: .utf8)
    }

    func set(key: String, value: String) throws {
        try remove(key: key)
        var item = query(key)
        item[kSecValueData as String] = Data(value.utf8)
        // Readable after the first unlock, never copied to another device.
        item[kSecAttrAccessible as String] = kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly
        let status = SecItemAdd(item as CFDictionary, nil)
        guard status == errSecSuccess else { throw failure(status) }
    }

    func remove(key: String) throws {
        let status = SecItemDelete(query(key) as CFDictionary)
        guard status == errSecSuccess || status == errSecItemNotFound else { throw failure(status) }
    }
}
