//! The keyed form of a machine's `instance_digest`, as the Rails app stored it.
//!
//! Rails derived the key with `Rails.application.key_generator.generate_key("report instance
//! digest")`: PBKDF2-HMAC-SHA256 over `secret_key_base`, 1000 iterations, 64 bytes (railties and
//! activesupport 8.1.4.1, `load_defaults` 7.0 or later). Every stored row was keyed that way, so
//! this must match it byte for byte, or every machine gets a second report on its next post.
use hmac::{Hmac, Mac};
use sha2::Sha256;

const SALT: &[u8] = b"report instance digest";
const ITERATIONS: u32 = 1000;
const KEY_BYTES: usize = 64;

/// Derives the HMAC key from `secret_key_base`. It is slow on purpose, so derive it once.
pub fn instance_key(secret_key_base: &str) -> [u8; KEY_BYTES] {
    let mut key = [0u8; KEY_BYTES];
    pbkdf2::pbkdf2_hmac::<Sha256>(secret_key_base.as_bytes(), SALT, ITERATIONS, &mut key);
    key
}

/// The stored digest for a client's digest: lowercase hex HMAC-SHA256.
pub fn digest_instance(key: &[u8; KEY_BYTES], client_digest: &str) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC takes a key of any length");
    mac.update(client_digest.as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Generated with Ruby's OpenSSL, the code path ActiveSupport::KeyGenerator uses:
    //   key = OpenSSL::PKCS5.pbkdf2_hmac(secret, "report instance digest", 1000, 64, OpenSSL::Digest::SHA256.new)
    //   OpenSSL::HMAC.hexdigest("SHA256", key, client)
    // Phase 1 confirms the same vector through Rails itself on production.
    include!("../tests/fixtures/parity/digest_vector.rs");

    #[test]
    fn matches_the_rails_key_generator() {
        let key = instance_key(SECRET);
        for (client, expected) in VECTORS {
            assert_eq!(digest_instance(&key, client), *expected, "client digest {client}");
        }
    }
}
