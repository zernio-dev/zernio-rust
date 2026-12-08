// Guards the User-Agent patch in .github/workflows/generate.yml: if regeneration
// stops applying it, this fails before anything is committed or published.
use zernio::apis::configuration::Configuration;

#[test]
fn default_user_agent_identifies_the_sdk() {
    assert_eq!(
        Configuration::default().user_agent.as_deref(),
        Some(concat!("zernio-rust/", env!("CARGO_PKG_VERSION")))
    );
}
