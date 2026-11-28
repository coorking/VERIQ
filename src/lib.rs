use p256::ecdsa::signature::{Signer, Verifier};
use p256::ecdsa::{Signature, SigningKey, VerifyingKey};
use qrcode::render::svg;
use qrcode::{EcLevel, QrCode};
use rand_core::{OsRng, RngCore};
use sha2::{Digest, Sha256};
use wasm_bindgen::prelude::*;

const PREFIXE_DEFI: &str = "veriq-defi-v1:";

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

fn lire_cle_publique(cle_pub: &str) -> Result<VerifyingKey, JsError> {
    let octets = depuis_hex(cle_pub)?;
    VerifyingKey::from_sec1_bytes(&octets).map_err(|_| JsError::new("Cl\u{e9} publique invalide"))
}

fn verifier_octets(cle: &VerifyingKey, message: &[u8], signature_hex: &str) -> Result<bool, JsError> {
    let octets = depuis_hex(signature_hex)?;
    let signature =
        Signature::from_slice(&octets).map_err(|_| JsError::new("Signature invalide"))?;
    Ok(cle.verify(message, &signature).is_ok())
}

/// Verifie qu'un defi est bien forme (16 octets en hexadecimal) et le renvoie en minuscules.
fn lire_nonce(nonce_hex: &str) -> Result<String, JsError> {
    let octets = depuis_hex(nonce_hex)?;
    if octets.len() != 16 {
        return Err(JsError::new("D\u{e9}fi invalide"));
    }
    Ok(vers_hex(&octets))
}

/// Texte exact qui est signe pour un defi. Le prefixe evite qu'une signature serve ailleurs.
fn message_defi(nonce_canonique: &str) -> Vec<u8> {
    format!("{}{}", PREFIXE_DEFI, nonce_canonique).into_bytes()
}

/// Fabrique une nouvelle cle secrete P-256 et la renvoie en texte hexadecimal.
#[wasm_bindgen]
pub fn creer_cle() -> String {
    let cle = SigningKey::random(&mut OsRng);
    vers_hex(&cle.to_bytes()[..])
}

/// Calcule la cle publique (format non compresse, 65 octets) a partir de la cle secrete.
#[wasm_bindgen]
pub fn cle_publique(cle_secrete: &str) -> Result<String, JsError> {
    let cle = lire_cle(cle_secrete)?;
    let point = cle.verifying_key().to_encoded_point(false);
    Ok(vers_hex(point.as_bytes()))
}

/// Verifie qu'une cle publique est valide (vrai point de la courbe P-256) et la renvoie en minuscules.
#[wasm_bindgen]
pub fn valider_cle_publique(cle_pub: &str) -> Result<String, JsError> {
    let octets = depuis_hex(cle_pub.trim())?;
    if octets.len() != 65 || octets[0] != 0x04 {
        return Err(JsError::new("Cl\u{e9} publique invalide"));
    }
    lire_cle_publique(&vers_hex(&octets))?;
    Ok(vers_hex(&octets))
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

/// Dessine un QR code (image SVG) pour un texte, par exemple un lien d'appairage.
#[wasm_bindgen]
pub fn qr_svg(texte: &str) -> Result<String, JsError> {
    let code = QrCode::with_error_correction_level(texte.as_bytes(), EcLevel::M)
        .map_err(|_| JsError::new("QR code impossible \u{e0} fabriquer"))?;
    Ok(code
        .render::<svg::Color>()
        .min_dimensions(260, 260)
        .dark_color(svg::Color("#000000"))
        .light_color(svg::Color("#ffffff"))
        .build())
}

/// Signe un message (ECDSA P-256 avec SHA-256) ; renvoie la signature (64 octets) en hexadecimal.
#[wasm_bindgen]
pub fn signer(cle_secrete: &str, message: &str) -> Result<String, JsError> {
    let cle = lire_cle(cle_secrete)?;
    let signature: Signature = cle.sign(message.as_bytes());
    Ok(vers_hex(&signature.to_bytes()[..]))
}

/// Verifie qu'une signature correspond bien a ce message et a cette cle publique.
#[wasm_bindgen]
pub fn verifier(cle_pub: &str, message: &str, signature_hex: &str) -> Result<bool, JsError> {
    let cle = lire_cle_publique(cle_pub)?;
    verifier_octets(&cle, message.as_bytes(), signature_hex)
}

/// Fabrique un defi : 16 octets aleatoires, en hexadecimal (32 caracteres).
#[wasm_bindgen]
pub fn nouveau_defi() -> String {
    let mut octets = [0u8; 16];
    OsRng.fill_bytes(&mut octets);
    vers_hex(&octets)
}

/// Repond a un defi : signe le defi et renvoie le code de reponse "defi-clepublique-signature".
#[wasm_bindgen]
pub fn repondre_defi(cle_secrete: &str, nonce: &str) -> Result<String, JsError> {
    let nonce = lire_nonce(nonce)?;
    let cle = lire_cle(cle_secrete)?;
    let signature: Signature = cle.sign(&message_defi(&nonce));
    let cle_pub = vers_hex(cle.verifying_key().to_encoded_point(false).as_bytes());
    Ok(format!(
        "{}-{}-{}",
        nonce,
        cle_pub,
        vers_hex(&signature.to_bytes()[..])
    ))
}

/// Resultat d'une reponse dont la signature est valide.
#[wasm_bindgen]
pub struct ReponseVerifiee {
    nonce: String,
    empreinte: String,
    cle_publique: String,
}

#[wasm_bindgen]
impl ReponseVerifiee {
    #[wasm_bindgen(getter)]
    pub fn nonce(&self) -> String {
        self.nonce.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn empreinte(&self) -> String {
        self.empreinte.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn cle_publique(&self) -> String {
        self.cle_publique.clone()
    }
}

/// Verifie un code de reponse. Renvoie une erreur si le code est abime ou si la signature est fausse.
#[wasm_bindgen]
pub fn verifier_reponse(code: &str) -> Result<ReponseVerifiee, JsError> {
    let morceaux: Vec<&str> = code.trim().split('-').collect();
    if morceaux.len() != 3 {
        return Err(JsError::new("R\u{e9}ponse mal form\u{e9}e"));
    }
    let nonce = lire_nonce(morceaux[0])?;
    let octets_cle = depuis_hex(morceaux[1])?;
    if octets_cle.len() != 65 || octets_cle[0] != 0x04 {
        return Err(JsError::new("Cl\u{e9} publique invalide"));
    }
    let cle = VerifyingKey::from_sec1_bytes(&octets_cle)
        .map_err(|_| JsError::new("Cl\u{e9} publique invalide"))?;
    if !verifier_octets(&cle, &message_defi(&nonce), morceaux[2])? {
        return Err(JsError::new("Signature fausse"));
    }
    let cle_hex = vers_hex(&octets_cle);
    let emp = empreinte(&cle_hex)?;
    Ok(ReponseVerifiee {
        nonce,
        empreinte: emp,
        cle_publique: cle_hex,
    })
}