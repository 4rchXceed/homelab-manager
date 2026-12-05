use std::path::Path;

use infrastructure::common::net::certgen::{generate_ca, generate_server_leaf};
use tempdir::TempDir;

#[test]
fn test_generate_self_signed_cert() {
    let tempdir =
        TempDir::new("homelab-manager-tests").expect("Failed to create temporary directory");

    let ips = vec![String::from("192.168.1.1")];

    let out_dir = tempdir.path();

    if out_dir.exists() {
        std::fs::remove_dir_all(out_dir).unwrap();
    }
    std::fs::create_dir_all(out_dir).unwrap();

    let (ca_cert, ca_key) = generate_ca().expect("Failed to generate CA");

    let r = generate_server_leaf(&ips, &ca_cert, &ca_key);

    assert!(r.is_ok());

    let (server_cert, server_key) = r.unwrap();

    let cert_pem = server_cert
        .to_pem()
        .expect("Failed to convert server certificate to PEM");

    let ca_cert_pem = ca_cert
        .to_pem()
        .expect("Failed to convert CA certificate to PEM");

    let key_pem = server_key
        .private_key_to_pem_pkcs8()
        .expect("Failed to convert server private key to PEM");

    std::fs::write(format!("{}/ca.crt", out_dir.display()), ca_cert_pem)
        .expect("Failed to write ca.crt");
    std::fs::write(format!("{}/server.key", out_dir.display()), key_pem)
        .expect("Failed to write server.key");
    std::fs::write(format!("{}/server.crt", out_dir.display()), cert_pem)
        .expect("Failed to write server.crt");

    if Path::new(&format!("{}/ca.crt", out_dir.display())).exists() {
        std::fs::remove_file(&format!("{}/ca.crt", out_dir.display())).unwrap();
    } else {
        panic!("ca.crt file was not created");
    }

    if Path::new(&format!("{}/server.key", out_dir.display())).exists() {
        std::fs::remove_file(&format!("{}/server.key", out_dir.display())).unwrap();
    } else {
        panic!("server.key file was not created");
    }
}
