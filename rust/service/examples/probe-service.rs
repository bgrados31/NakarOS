// Allows testing the service while other subcommands are being developed.
fn main() {
    assert_eq!(std::env::args().nth(1).as_deref(), Some("service"));
    std::process::exit(nakar_service::main(&[]));
}
