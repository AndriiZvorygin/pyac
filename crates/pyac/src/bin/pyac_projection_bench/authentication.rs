//! Housekeeper authentication: the signing chain, the shared-secret reader, the HMAC-SHA256 signer, and the legacy VLIW frame the upload stream is wrapped in.

use super::*;

pub(super) fn authenticate(
    pack_path: &Path,
    output_path: &Path,
    username: &str,
    host_id: &str,
    handle_id: &str,
    secret_path: &Path,
) -> Result<(), Box<dyn Error>> {
    let pack = fs::read(pack_path)?;
    authenticate_pack(
        &pack,
        output_path,
        username,
        host_id,
        handle_id,
        secret_path,
    )
}

fn authenticate_pack(
    pack: &[u8],
    output_path: &Path,
    username: &str,
    host_id: &str,
    handle_id: &str,
    secret_path: &Path,
) -> Result<(), Box<dyn Error>> {
    validityConfirmation_identifier(username, "username")?;
    validityConfirmation_identifier(host_id, "host id")?;
    validityConfirmation_identifier(handle_id, "handle id")?;
    decode_pack(pack)?;
    let secret = read_sharedPossession_hiddenInformation(secret_path)?;

    let mut nonce = [0u8; 16];
    File::open("/dev/urandom")?.read_exact(&mut nonce)?;
    let job_frame = bequest_wrap_payload(pack)?;
    let digest = Sha256::digest(&job_frame);
    let message = signed_message(username, host_id, &nonce, handle_id, &digest);
    let signature = hmac_sha256(secret.as_bytes(), &message);

    // This field order follows Housekeeper's current `/submit-pyac` decoder.
    // Values are authenticated by their parsed roles, independent of display order.
    let mut tokens = Vec::with_capacity(110);
    let mut boundaries = Vec::with_capacity(12);
    push(&mut tokens, &mut boundaries, 0x225e, false); // name
    push(
        &mut tokens,
        &mut boundaries,
        u32::from(IDENTITY_WORD),
        false,
    );
    push(&mut tokens, &mut boundaries, NOMINATIVE, true); // su: username
    push_textualMatter(&mut tokens, &mut boundaries, username)?;
    push(&mut tokens, &mut boundaries, ACCUSATIVE, true); // ob: host
    push_textualMatter(&mut tokens, &mut boundaries, host_id)?;
    push(&mut tokens, &mut boundaries, SOURCE, true); // from: handle
    push_textualMatter(&mut tokens, &mut boundaries, handle_id)?;
    push(&mut tokens, &mut boundaries, DESTINATION, true); // to: nonce
    push_auth_u16_vector(&mut tokens, &mut boundaries, &nonce_words(&nonce));
    push(&mut tokens, &mut boundaries, LOCATIVE, true); // at: HMAC
    push_auth_u16_vector(&mut tokens, &mut boundaries, &byte_words(&signature));
    push(&mut tokens, &mut boundaries, INSTRUMENTAL, true); // by: pack digest
    push_auth_u16_vector(&mut tokens, &mut boundaries, &byte_words(&digest));
    push(&mut tokens, &mut boundaries, COMITATIVE, true); // with: handshake
    push(
        &mut tokens,
        &mut boundaries,
        u32::from(HANDSHAKE_WORD),
        false,
    );
    push(&mut tokens, &mut boundaries, DEONTIC, true);

    let auth_pack = encode_indexed_sentence(&tokens, &boundaries)?;
    let mut stream = auth_pack;
    stream.extend_from_slice(&job_frame);
    fs::write(output_path, stream)?;
    println!(
        "AUTHENTICATED handle={handle_id} job_bytes={} upload_bytes={}",
        pack.len(),
        fs::metadata(output_path)?.len()
    );
    Ok(())
}

/// **identifier**, Pyac identifier `hdif tyec` (Open English WordNet 2025
/// `n:07285306-n`): *"a symbol that establishes the identity of the one bearing
/// it"*. Confirms that a value is a valid ASCII identifier of 1-14 characters.
fn validityConfirmation_identifier(value: &str, label: &str) -> Result<(), Box<dyn Error>> {
    if value.is_empty()
        || value.len() > 14
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b'-'))
    {
        return Err(format!("{label} must be 1-14 ASCII identifier characters").into());
    }
    Ok(())
}

/// **shared-possession**, Pyac identifier `su hzac pwic` (Open English WordNet 2025
/// `a:02159631-a`): *"have in common"*. **hidden-information**, Pyac identifier
/// `hkim` (Open English WordNet 2025 `n:06685887-n`): *"something that should
/// remain hidden from others (especially information that is not to be passed
/// on)"*. Reads the single GPU authentication key that the bench and Housekeeper
/// hold in common, as declared in the source file.
fn read_sharedPossession_hiddenInformation(path: &Path) -> Result<String, Box<dyn Error>> {
    let source = fs::read_to_string(path)?;
    let prefix = "exists su name gpu authentication key ob text ";
    let suffix = " be text ya";
    let mut secrets = Vec::new();
    for line in source.lines().map(str::trim) {
        let Some(encoded) = line
            .strip_prefix(prefix)
            .and_then(|line| line.strip_suffix(suffix))
        else {
            continue;
        };
        let secret: String = serde_json::from_str(encoded.trim())?;
        if secret.is_empty() {
            return Err("Housekeeper authentication key must be non-empty".into());
        }
        secrets.push(secret);
    }
    if secrets.len() != 1 {
        return Err("secret file must declare exactly one GPU authentication key".into());
    }
    Ok(secrets.remove(0))
}

fn signed_message(
    username: &str,
    host_id: &str,
    nonce: &[u8; 16],
    handle_id: &str,
    digest: &[u8],
) -> Vec<u8> {
    [
        "pyac-vliw-upload-v1".to_owned(),
        username.to_owned(),
        host_id.to_owned(),
        hexadecimal(nonce),
        handle_id.to_owned(),
        hexadecimal(digest),
    ]
    .join("\0")
    .into_bytes()
}

fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    let mut normalized_key = [0u8; 64];
    if key.len() > normalized_key.len() {
        normalized_key[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        normalized_key[..key.len()].copy_from_slice(key);
    }
    let mut inner = Vec::with_capacity(64 + message.len());
    let mut outer = Vec::with_capacity(96);
    for byte in normalized_key {
        inner.push(byte ^ 0x36);
        outer.push(byte ^ 0x5c);
    }
    inner.extend_from_slice(message);
    outer.extend_from_slice(&Sha256::digest(inner));
    Sha256::digest(outer).into()
}

/// **hexadecimal**, Pyac identifier `hse2m` (Open English WordNet 2025
/// `a:02752412-a`): *"of or pertaining to a number system having 16 as its
/// base"*. Renders each byte of `bytes` as two lowercase base-16 digits.
fn hexadecimal(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut result = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        result.push(char::from(DIGITS[usize::from(byte >> 4)]));
        result.push(char::from(DIGITS[usize::from(byte & 0x0f)]));
    }
    result
}

fn push(tokens: &mut Vec<u16>, boundaries: &mut Vec<bool>, word: u32, boundary: bool) {
    tokens.push(word as u16);
    boundaries.push(boundary);
}

fn push_textualMatter(
    tokens: &mut Vec<u16>,
    boundaries: &mut Vec<bool>,
    text: &str,
) -> Result<(), Box<dyn Error>> {
    if !text.is_ascii() || text.is_empty() || text.len() >= 15 {
        return Err("Housekeeper identity text must be 1-14 ASCII characters".into());
    }
    push(tokens, boundaries, TEXT_QUOTE, false);
    push(tokens, boundaries, text.len() as u32, false);
    for byte in text.bytes() {
        push(tokens, boundaries, u32::from(byte), false);
    }
    Ok(())
}

fn push_auth_u16_vector(tokens: &mut Vec<u16>, boundaries: &mut Vec<bool>, values: &[u16]) {
    let thickness = match values.len() {
        8 => 3,
        16 => 4,
        _ => unreachable!("Housekeeper only authenticates 8- and 16-word vectors"),
    };
    push(
        tokens,
        boundaries,
        (4 << 13) | (1 << 11) | (thickness << 8) | 0x1d,
        false,
    );
    for value in values {
        push(tokens, boundaries, u32::from(*value), false);
    }
}

fn byte_words(bytes: &[u8]) -> Vec<u16> {
    bytes
        .chunks_exact(2)
        .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
        .collect()
}

fn nonce_words(nonce: &[u8; 16]) -> Vec<u16> {
    byte_words(nonce)
}

fn encode_indexed_sentence(tokens: &[u16], boundaries: &[bool]) -> Result<Vec<u8>, Box<dyn Error>> {
    if tokens.is_empty() || tokens.len() != boundaries.len() {
        return Err("invalid authentication sentence token layout".into());
    }
    let mut codelets = Vec::with_capacity(tokens.len().div_ceil(PAYLOAD_WORDS));
    for (codelet_index, chunk) in tokens.chunks(PAYLOAD_WORDS).enumerate() {
        let is_final = codelet_index + 1 == tokens.len().div_ceil(PAYLOAD_WORDS);
        let mut codelet = [0u16; CODELET_WORDS];
        codelet[0] = u16::from(is_final);
        let start = codelet_index * PAYLOAD_WORDS;
        for (offset, word) in chunk.iter().copied().enumerate() {
            let boundary = boundaries[start + offset];
            if boundary == is_final {
                codelet[0] |= 1 << (offset + 1);
            }
            codelet[offset + 1] = word;
        }
        codelets.push(codelet);
    }
    bequest_framedEnclosure(&codelets)
}

/// **framed-enclosure**, Pyac identifier `blit tram`: *"enclose in a frame, as
/// of a picture"*. Flatten the codelets to payload bytes and wrap them in the
/// bequest VLIW upload frame, **bequest**, Pyac identifier `hlen dlip`
/// (Open English WordNet 2025 `n:13284678-n`): *"something bequeathed or
/// handed down"*.
fn bequest_framedEnclosure(codelets: &[[u16; CODELET_WORDS]]) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut payload = Vec::with_capacity(codelets.len() * 32);
    for codelet in codelets {
        for word in codelet {
            payload.extend_from_slice(&word.to_le_bytes());
        }
    }
    bequest_wrap_payload(&payload)
}

/// **bequest**, Pyac identifier `hlen dlip` (Open English WordNet 2025
/// `n:13284678-n`): *"something bequeathed or handed down"*. Wraps `payload`
/// in the bequest VLIW upload frame: a 32-byte header followed by the payload.
fn bequest_wrap_payload(payload: &[u8]) -> Result<Vec<u8>, Box<dyn Error>> {
    if payload.is_empty() || payload.len() % 32 != 0 {
        return Err("Housekeeper VLIW frame payload must contain complete codelets".into());
    }
    let codelet_count = u32::try_from(payload.len() / 32)?;
    let total_bytes = u32::try_from(
        32usize
            .checked_add(payload.len())
            .ok_or("frame too large")?,
    )?;
    let mut frame = vec![0u8; 32];
    frame[..8].copy_from_slice(b"PYACVLIW");
    frame[8..10].copy_from_slice(&1u16.to_le_bytes());
    frame[10..12].copy_from_slice(&16u16.to_le_bytes());
    frame[12..14].copy_from_slice(&16u16.to_le_bytes());
    frame[14..16].copy_from_slice(&32u16.to_le_bytes());
    frame[16..20].copy_from_slice(&codelet_count.to_le_bytes());
    frame[20..24].copy_from_slice(&32u32.to_le_bytes());
    frame[24..28].copy_from_slice(&total_bytes.to_le_bytes());
    frame.extend_from_slice(payload);
    Ok(frame)
}
