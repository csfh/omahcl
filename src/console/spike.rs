//! Temporary checks for the Cloud rehearsal environment. Delete before cutover.
use laravel::console::{Console, command};

/// Check that SECRET_KEY_BASE is production's, and print the CPU architecture.
#[command("spike:check")]
pub async fn check(
    /// The digest Rails on production stores for 64 zeros. It is kept out of the repository.
    #[arg(long)]
    expect: String,
    console: &mut Console,
) -> laravel::Result<()> {
    console.info(format!("arch: {}", std::env::consts::ARCH));
    match std::env::var("SECRET_KEY_BASE") {
        Ok(secret) if !secret.is_empty() => {
            let key = crate::digest::instance_key(&secret);
            let digest = crate::digest::digest_instance(&key, &"0".repeat(64));
            if digest == expect.trim().to_ascii_lowercase() {
                console.success("SECRET_KEY_BASE matches production's");
            } else {
                console.error("SECRET_KEY_BASE does not match production's");
            }
        }
        _ => console.error("SECRET_KEY_BASE is not set"),
    }
    Ok(())
}
