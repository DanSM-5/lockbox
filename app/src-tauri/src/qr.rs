//! QR codes for sharing keys (D-034, D-036). The UI gets the grid of modules and draws it as
//! SVG, dark on white with a quiet zone, so it prints and scans the same in either theme.

use lockbox_core::keys;
use lockbox_core::secrecy::{ExposeSecret, SecretString};
use lockbox_core::share;
use qrcode::{Color, EcLevel, QrCode};
use serde::Serialize;

use crate::UiError;

/// A QR code as the UI draws it: `width` × `width` modules, row by row, `1` for dark.
#[derive(Debug, Serialize, PartialEq)]
pub struct QrView {
    pub width: usize,
    pub modules: String,
}

/// Public keys use level L: they're shown full-screen, and a post-quantum key is big (D-036).
/// Secrets (backup sheet, transfers) use M, which survives a crease or smudge on paper.
fn make(text: &str, level: EcLevel) -> Result<QrView, UiError> {
    let code = QrCode::with_error_correction_level(text.as_bytes(), level)
        .map_err(|e| UiError::new("generic", format!("can't make a QR code: {e}")))?;
    let modules = code.to_colors().iter().map(|c| if *c == Color::Dark { '1' } else { '0' }).collect();
    Ok(QrView { width: code.width(), modules })
}

/// The QR code for a public key (yours or a saved one).
pub fn for_recipient(recipient: &str) -> Result<QrView, UiError> {
    keys::recipient_kind(recipient)?;
    make(&share::qr_text_for_recipient(recipient), EcLevel::L)
}

/// The QR code for a secret key, from identity text (only the key line goes in).
pub fn for_secret(identity: &SecretString) -> Result<QrView, UiError> {
    let line = share::secret_line(identity)?;
    make(line.expose_secret(), EcLevel::M)
}

/// The QR code for a sealed key transfer (D-035).
#[cfg_attr(not(test), expect(dead_code, reason = "the transfer screen comes in step 4"))]
pub fn for_transfer(sealed: &str) -> Result<QrView, UiError> {
    make(sealed, EcLevel::M)
}

/// Finds and reads a QR code in a grayscale picture (desktop; D-037). None if there isn't one.
#[cfg(not(target_os = "android"))]
pub fn decode_gray(width: usize, height: usize, pixels: &[u8]) -> Result<Option<String>, UiError> {
    if width == 0 || height == 0 || pixels.len() != width * height {
        return Err(UiError::new("generic", "the picture data doesn't match its size"));
    }
    let mut img = rqrr::PreparedImage::prepare_from_greyscale(width, height, |x, y| pixels[y * width + x]);
    Ok(img.detect_grids().iter().find_map(|g| g.decode().ok()).map(|(_, text)| text))
}

/// What a scanned QR code holds, for the UI to offer the next step (D-034). Secret content
/// isn't echoed back: the UI already has the text it scanned.
#[derive(Debug, Serialize, PartialEq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ScanView {
    #[serde(rename_all = "camelCase")]
    PublicKey { recipient: String, key_kind: &'static str, own: bool },
    Transfer,
    SecretKey,
    Unknown,
}

pub fn classify(text: &str, own_key: Option<&str>) -> ScanView {
    match share::classify(text) {
        share::Scanned::PublicKey { recipient, kind } => ScanView::PublicKey {
            own: own_key.is_some_and(|k| share::is_own_key(k, &recipient)),
            key_kind: kind.name(),
            recipient,
        },
        share::Scanned::Transfer(_) => ScanView::Transfer,
        share::Scanned::SecretKey(_) => ScanView::SecretKey,
        share::Scanned::Unknown => ScanView::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lockbox_core::keys::KeyKind;

    /// Draws the QR as a picture (4 px per module, 4-module quiet zone) and reads it back.
    fn read_back(qr: &QrView) -> String {
        const PX: usize = 4;
        let side = (qr.width + 8) * PX;
        let bits = qr.modules.as_bytes();
        let mut img = rqrr::PreparedImage::prepare_from_greyscale(side, side, |x, y| {
            let (mx, my) = ((x / PX).wrapping_sub(4), (y / PX).wrapping_sub(4));
            if mx < qr.width && my < qr.width && bits[my * qr.width + mx] == b'1' { 0 } else { 255 }
        });
        let grids = img.detect_grids();
        assert_eq!(grids.len(), 1, "one QR code in the picture");
        grids[0].decode().unwrap().1
    }

    #[test]
    fn public_keys_roundtrip_in_capitals_at_a_scannable_size() {
        let pq = keys::generate(KeyKind::PostQuantum).unwrap();
        let qr = for_recipient(&pq.recipient).unwrap();
        assert!(qr.width <= 125, "post-quantum public key QR is {0}×{0}", qr.width);
        assert_eq!(qr.modules.len(), qr.width * qr.width);
        let text = read_back(&qr);
        assert_eq!(text, pq.recipient.to_ascii_uppercase());
        assert!(matches!(share::classify(&text), share::Scanned::PublicKey { recipient, .. } if recipient == pq.recipient));

        let classic = keys::generate(KeyKind::Classic).unwrap();
        assert_eq!(read_back(&for_recipient(&classic.recipient).unwrap()), classic.recipient.to_ascii_uppercase());

        assert!(for_recipient("not a key").is_err());
    }

    #[test]
    fn secret_keys_roundtrip_without_comments() {
        let kp = keys::generate(KeyKind::PostQuantum).unwrap();
        let qr = for_secret(&kp.identity).unwrap();
        assert!(qr.width <= 41, "secret key QR is {0}×{0}", qr.width);
        match share::classify(&read_back(&qr)) {
            share::Scanned::SecretKey(s) => assert_eq!(keys::recipient_of(&s).unwrap(), kp.recipient),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn pictures_are_decoded_and_classified() {
        let kp = keys::generate(KeyKind::PostQuantum).unwrap();
        let qr = for_recipient(&kp.recipient).unwrap();
        // A picture with the QR off-centre on a grey background, 3 px per module.
        let (w, h, px) = (qr.width * 3 + 200, qr.width * 3 + 120, 3);
        let bits = qr.modules.as_bytes();
        let mut pixels = vec![200u8; w * h];
        for y in 0..qr.width * px + 24 {
            for x in 0..qr.width * px + 24 {
                let (mx, my) = ((x / px).wrapping_sub(4), (y / px).wrapping_sub(4));
                let dark = mx < qr.width && my < qr.width && bits[my * qr.width + mx] == b'1';
                pixels[(y + 40) * w + x + 100] = if dark { 10 } else { 250 };
            }
        }
        let text = decode_gray(w, h, &pixels).unwrap().expect("a QR code");
        assert_eq!(
            classify(&text, None),
            ScanView::PublicKey { recipient: kp.recipient.clone(), key_kind: "post-quantum", own: false }
        );
        assert!(matches!(classify(&text, Some(&kp.recipient)), ScanView::PublicKey { own: true, .. }));
        assert_eq!(decode_gray(10, 10, &[255; 100]).unwrap(), None);
        assert!(decode_gray(10, 10, &[0; 5]).is_err());
        assert_eq!(classify("hello", None), ScanView::Unknown);
    }

    #[test]
    fn transfers_roundtrip() {
        let kp = keys::generate(KeyKind::PostQuantum).unwrap();
        let code = share::new_transfer_code().unwrap();
        let sealed = share::seal_transfer(&kp.identity, &code).unwrap();
        let qr = for_transfer(&sealed).unwrap();
        assert!(qr.width <= 89, "transfer QR is {0}×{0}", qr.width);
        let text = read_back(&qr);
        assert!(matches!(share::classify(&text), share::Scanned::Transfer(_)));
        let opened = share::open_transfer(&text, code.expose_secret()).unwrap();
        assert_eq!(keys::recipient_of(&opened).unwrap(), kp.recipient);
    }
}
