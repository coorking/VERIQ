use p256::ecdsa::signature::{Signer, Verifier};
use p256::ecdsa::{Signature, SigningKey, VerifyingKey};
use p256::elliptic_curve::sec1::ToEncodedPoint;
use rand_core::OsRng;
use sha2::{Digest, Sha256};
use wasm_bindgen::prelude::*;

fn vers_hex(octets: &[u8]) -> String {
    octets.iter().map(|o| format!("{:02x}", o)).collect()
}

fn depuis_hex(texte: &str) -> Result<Vec<u8>, JsError> {
    if texte.len() % 2 != 0 || !texte.is_ascii() {
        return Err(JsError::new("Texte hexad\u{e9}cimal invalide"));
    }
    (0..texte.len())
        .step_by(2)
        .map(|i| {
            u8::from_str_radix(&texte[i..i + 2], 16)
                .map_err(|_| JsError::new("Texte hexad\u{e9}cimal invalide"))
        })
        .collect()
}

fn lire_cle(cle_secrete: &str) -> Result<SigningKey, JsError> {
    let octets = depuis_hex(cle_secrete)?;
    SigningKey::from_slice(&octets).map_err(|_| JsError::new("Cl\u{e9} secr\u{e8}te invalide"))
}

/// Fabrique une nouvelle cle secrete P-256 et la renvoie en texte hexadecimal.
#[wasm_bindgen]
pub fn creer_cle() -> String {
    let cle = SigningKey::random(&mut OsRng);
    vers_hex(cle.to_bytes().as_slice())
}

/// Calcule la cle publique (format non compresse, 65 octets) a partir de la cle secrete.
#[wasm_bindgen]
pub fn cle_publique(cle_secrete: &str) -> Result<String, JsError> {
    let cle = lire_cle(cle_secrete)?;
    let point = cle.verifying_key().to_encoded_point(false);
    Ok(vers_hex(point.as_bytes()))
}

/// Empreinte lisible d'une cle publique : 10 octets du SHA-256, en 5 groupes de 4 caracteres.
#[wasm_bindgen]
pub fn empreinte(cle_pub: &str) -> Result<String, JsError> {
    let octets = depuis_hex(cle_pub)?;
    if octets.len() != 65 || octets[0] != 0x04 {
        return Err(JsError::new("Cl\u{e9} publique invalide"));
    }
    let condense = Sha256::digest(&octets);
    let texte: String = condense[..10].iter().map(|o| format!("{:02X}", o)).collect();
    let groupes: Vec<&str> = (0..texte.len()).step_by(4).map(|i| &texte[i..i + 4]).collect();
    Ok(groupes.join("-"))
}

/// Signe un message (ECDSA P-256 avec SHA-256) ; renvoie la signature (64 octets) en hexadecimal.
#[wasm_bindgen]
pub fn signer(cle_secrete: &str, message: &str) -> Result<String, JsError> {
    let cle = lire_cle(cle_secrete)?;
    let signature: Signature = cle.sign(message.as_bytes());
    Ok(vers_hex(signature.to_bytes().as_slice()))
}

/// Verifie qu'une signature correspond bien a ce message et a cette cle publique.
#[wasm_bindgen]
pub fn verifier(cle_pub: &str, message: &str, signature_hex: &str) -> Result<bool, JsError> {
    let octets_cle = depuis_hex(cle_pub)?;
    let cle = VerifyingKey::from_sec1_bytes(&octets_cle)
        .map_err(|_| JsError::new("Cl\u{e9} publique invalide"))?;
    let octets_signature = depuis_hex(signature_hex)?;
    let signature = Signature::from_slice(&octets_signature)
        .map_err(|_| JsError::new("Signature invalide"))?;
    Ok(cle.verify(message.as_bytes(), &signature).is_ok())
}