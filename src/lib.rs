//! Solana Token Powers Manifest, version 2.
//!
//! One instruction, `Write`. It stores a manifest for a subject (a program or a mint) in the program-derived account
//! `["powers-manifest", subject]`. Only the authority that can change the subject may write:
//!   - a program: its upgrade authority, read from its ProgramData account; the deploy slot written must be the
//!     slot of the code now deployed, so a manifest is always bound to the code it describes;
//!   - a mint (SPL Token or Token-2022): its metadata update authority if it has one (the Token-2022 metadata held
//!     in the mint, or else the authority of its metadata pointer), and otherwise its mint authority. The metadata
//!     authority is the one that already says what the token is called and where its documents are, and it stays
//!     when the supply is fixed and the mint authority is removed.
//! A subject with no such authority (an immutable program, a mint with every such authority removed) can have a
//! manifest written once, by anyone, and never changed: a verifier then checks it entirely against the chain.
//!
//! The code hash is stored as written, not computed here: hashing a program of a megabyte would cost more compute
//! than one instruction has. A verifier checks it off chain against the deployed bytes and the deploy slot.
//! There is no admin, no other instruction, and nothing this program can do to the subject.

use solana_program::{
    account_info::{next_account_info, AccountInfo},
    bpf_loader_upgradeable,
    clock::Clock,
    entrypoint::ProgramResult,
    msg,
    program::{invoke, invoke_signed},
    program_error::ProgramError,
    pubkey,
    pubkey::Pubkey,
    rent::Rent,
    system_instruction, system_program,
    sysvar::Sysvar,
};

#[cfg(not(feature = "no-entrypoint"))]
solana_program::entrypoint!(process_instruction);

#[cfg(not(feature = "no-entrypoint"))]
solana_security_txt::security_txt! {
    name: "Solana Token Powers Manifest",
    project_url: "https://vitnigateway.com/",
    contacts: "link:https://vitnigateway.com/",
    policy: "https://github.com/Gogga/solana-token-powers-manifest/blob/main/SECURITY.md",
    preferred_languages: "en,no",
    source_code: "https://github.com/Gogga/solana-token-powers-manifest"
}

pub const SEED: &[u8] = b"powers-manifest";
pub const DISCRIMINATOR: [u8; 8] = *b"PWRMANIF";
pub const VERSION: u8 = 2;
/// Token-2022: a mint with extensions is padded to the size of a token account, then a byte saying which it is.
const BASE_MINT_LEN: usize = 82;
const ACCOUNT_TYPE_AT: usize = 165;
const ACCOUNT_TYPE_MINT: u8 = 1;
const MULTISIG_LEN: usize = 355;
const EXT_METADATA_POINTER: u16 = 18;
const EXT_TOKEN_METADATA: u16 = 19;
pub const TOKEN: Pubkey = pubkey!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");
pub const TOKEN_2022: Pubkey = pubkey!("TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb");
pub const MAX_URI: usize = 200;
pub const MAX_INLINE: usize = 9_000;

/// Errors, numbered so a client can name them.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum ManifestError {
    BadInstruction = 1,
    WrongManifestAddress = 2,
    NotAProgram = 3,
    WrongProgramData = 4,
    NotTheAuthority = 5,
    WrongDeploySlot = 6,
    NotAMint = 7,
    ImmutableAlreadyWritten = 8,
    TooLarge = 9,
    NotSigner = 10,
}
impl From<ManifestError> for ProgramError {
    fn from(e: ManifestError) -> Self {
        ProgramError::Custom(e as u32)
    }
}

/// What a writer sends.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct WriteArgs {
    pub subject_kind: u8, // 0 = program, 1 = mint
    pub code_hash: [u8; 32],
    pub deploy_slot: u64,
    pub content_hash: [u8; 32],
    pub uri: Vec<u8>,
    pub inline: Vec<u8>,
}

/// Instruction data: tag 0, then the arguments in order (u16 length before the URI, u32 before the inline JSON).
pub fn encode_write(a: &WriteArgs) -> Vec<u8> {
    let mut v = vec![0u8, a.subject_kind];
    v.extend_from_slice(&a.code_hash);
    v.extend_from_slice(&a.deploy_slot.to_le_bytes());
    v.extend_from_slice(&a.content_hash);
    v.extend_from_slice(&(a.uri.len() as u16).to_le_bytes());
    v.extend_from_slice(&a.uri);
    v.extend_from_slice(&(a.inline.len() as u32).to_le_bytes());
    v.extend_from_slice(&a.inline);
    v
}

pub fn decode_write(d: &[u8]) -> Result<WriteArgs, ManifestError> {
    let bad = ManifestError::BadInstruction;
    fn take(d: &[u8], at: usize, n: usize) -> Result<&[u8], ManifestError> {
        d.get(at..at + n).ok_or(ManifestError::BadInstruction)
    }
    if d.first() != Some(&0) {
        return Err(bad);
    }
    let subject_kind = *d.get(1).ok_or(bad)?;
    if subject_kind > 1 {
        return Err(bad);
    }
    let code_hash: [u8; 32] = take(d, 2, 32)?.try_into().map_err(|_| bad)?;
    let deploy_slot = u64::from_le_bytes(take(d, 34, 8)?.try_into().map_err(|_| bad)?);
    let content_hash: [u8; 32] = take(d, 42, 32)?.try_into().map_err(|_| bad)?;
    let ul = u16::from_le_bytes(take(d, 74, 2)?.try_into().map_err(|_| bad)?) as usize;
    let uri = take(d, 76, ul)?.to_vec();
    let at = 76 + ul;
    let il = u32::from_le_bytes(take(d, at, 4)?.try_into().map_err(|_| bad)?) as usize;
    let inline = take(d, at + 4, il)?.to_vec();
    if at + 4 + il != d.len() {
        return Err(bad);
    }
    if uri.len() > MAX_URI || inline.len() > MAX_INLINE {
        return Err(ManifestError::TooLarge);
    }
    Ok(WriteArgs { subject_kind, code_hash, deploy_slot, content_hash, uri, inline })
}

/// The stored account: discriminator and version, then the fields, with `written_by` and `written_at` set here.
pub fn encode_account(subject: &Pubkey, a: &WriteArgs, written_by: &Pubkey, written_at: i64) -> Vec<u8> {
    let mut v = DISCRIMINATOR.to_vec();
    v.push(VERSION);
    v.extend_from_slice(subject.as_ref());
    v.push(a.subject_kind);
    v.extend_from_slice(&a.code_hash);
    v.extend_from_slice(&a.deploy_slot.to_le_bytes());
    v.extend_from_slice(written_by.as_ref());
    v.extend_from_slice(&written_at.to_le_bytes());
    v.extend_from_slice(&a.content_hash);
    v.extend_from_slice(&(a.uri.len() as u16).to_le_bytes());
    v.extend_from_slice(&a.uri);
    v.extend_from_slice(&(a.inline.len() as u32).to_le_bytes());
    v.extend_from_slice(&a.inline);
    v
}

pub fn manifest_address(subject: &Pubkey, program_id: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[SEED, subject.as_ref()], program_id)
}

/// A program account of the upgradeable loader points to its ProgramData (variant 2).
pub fn programdata_of(program_data: &[u8]) -> Option<Pubkey> {
    if program_data.len() < 36 || program_data[0..4] != 2u32.to_le_bytes() {
        return None;
    }
    Pubkey::try_from(&program_data[4..36]).ok()
}

/// ProgramData (variant 3): the slot of the deploy and the upgrade authority, if any.
pub fn read_programdata(d: &[u8]) -> Option<(u64, Option<Pubkey>)> {
    if d.len() < 45 || d[0..4] != 3u32.to_le_bytes() {
        return None;
    }
    let slot = u64::from_le_bytes(d[4..12].try_into().ok()?);
    let auth = if d[12] == 1 { Some(Pubkey::try_from(&d[13..45]).ok()?) } else { None };
    Some((slot, auth))
}

/// Is this the data of a mint? SPL Token: exactly 82 bytes, initialized. Token-2022: the same, or with extensions,
/// where the byte after the padding says "mint". A token account or a multisig of either program is not a mint.
pub fn is_mint(d: &[u8], token_2022: bool) -> bool {
    if d.len() < BASE_MINT_LEN || d[45] != 1 {
        return false;
    }
    if d.len() == BASE_MINT_LEN {
        return true;
    }
    // 355 bytes is a multisig: Token-2022 never gives a mint or a token account that length
    token_2022 && d.len() > ACCOUNT_TYPE_AT && d.len() != MULTISIG_LEN && d[ACCOUNT_TYPE_AT] == ACCOUNT_TYPE_MINT
}

/// A mint's authority: COption<Pubkey> at the start of an SPL Token or Token-2022 mint.
pub fn read_mint_authority(d: &[u8]) -> Option<Option<Pubkey>> {
    if d.len() < BASE_MINT_LEN {
        return None;
    }
    match u32::from_le_bytes(d[0..4].try_into().ok()?) {
        0 => Some(None),
        1 => Some(Some(Pubkey::try_from(&d[4..36]).ok()?)),
        _ => None,
    }
}

/// The value of one Token-2022 extension of a mint, if it has it. Extensions follow the account type byte as
/// (type u16, length u16, value).
pub fn mint_extension(d: &[u8], wanted: u16) -> Option<&[u8]> {
    let mut at = ACCOUNT_TYPE_AT + 1;
    while at + 4 <= d.len() {
        let ty = u16::from_le_bytes(d[at..at + 2].try_into().ok()?);
        let len = u16::from_le_bytes(d[at + 2..at + 4].try_into().ok()?) as usize;
        if ty == 0 {
            return None; // the rest is unused space
        }
        let value = d.get(at + 4..at + 4 + len)?;
        if ty == wanted {
            return Some(value);
        }
        at += 4 + len;
    }
    None
}

/// A Token-2022 mint's metadata update authority: that of the metadata held in the mint, or else the authority of
/// its metadata pointer. Both store "none" as 32 zero bytes.
pub fn read_metadata_authority(d: &[u8]) -> Option<Pubkey> {
    for ext in [EXT_TOKEN_METADATA, EXT_METADATA_POINTER] {
        if let Some(v) = mint_extension(d, ext) {
            let key = Pubkey::try_from(v.get(0..32)?).ok()?;
            if key != Pubkey::default() {
                return Some(key);
            }
        }
    }
    None
}

/// Who may write for a mint: the metadata update authority if there is one, otherwise the mint authority.
pub fn mint_writer(d: &[u8], token_2022: bool) -> Option<Option<Pubkey>> {
    if !is_mint(d, token_2022) {
        return None;
    }
    if token_2022 && d.len() > ACCOUNT_TYPE_AT {
        if let Some(k) = read_metadata_authority(d) {
            return Some(Some(k));
        }
    }
    read_mint_authority(d)
}

/// Everything the instruction checks before it writes, as a pure function.
/// `subject_data_*` is the ProgramData account for a program, and the mint itself for a mint.
/// Returns who the manifest is written by.
#[allow(clippy::too_many_arguments)]
pub fn authorize(
    a: &WriteArgs,
    subject: &Pubkey,
    subject_owner: &Pubkey,
    subject_bytes: &[u8],
    subject_data_key: &Pubkey,
    subject_data_owner: &Pubkey,
    subject_data_bytes: &[u8],
    signer: &Pubkey,
    signer_signed: bool,
    already_written: bool,
) -> Result<Pubkey, ManifestError> {
    if !signer_signed {
        return Err(ManifestError::NotSigner);
    }
    let authority = if a.subject_kind == 0 {
        if *subject_owner != bpf_loader_upgradeable::id() {
            return Err(ManifestError::NotAProgram);
        }
        if programdata_of(subject_bytes) != Some(*subject_data_key) || *subject_data_owner != bpf_loader_upgradeable::id() {
            return Err(ManifestError::WrongProgramData);
        }
        let (slot, auth) = read_programdata(subject_data_bytes).ok_or(ManifestError::WrongProgramData)?;
        if slot != a.deploy_slot {
            return Err(ManifestError::WrongDeploySlot);
        }
        auth
    } else {
        if *subject_owner != TOKEN && *subject_owner != TOKEN_2022 {
            return Err(ManifestError::NotAMint);
        }
        if subject_data_key != subject {
            return Err(ManifestError::NotAMint);
        }
        mint_writer(subject_bytes, *subject_owner == TOKEN_2022).ok_or(ManifestError::NotAMint)?
    };
    match authority {
        Some(auth) if auth == *signer => Ok(*signer),
        Some(_) => Err(ManifestError::NotTheAuthority),
        // nobody can change the subject: one write, by anyone, and never again
        None if already_written => Err(ManifestError::ImmutableAlreadyWritten),
        None => Ok(*signer),
    }
}

/// Accounts: manifest (w), subject, subject data (ProgramData, or the mint again), authority (signer),
/// payer (signer, w), system program.
pub fn process_instruction(program_id: &Pubkey, accounts: &[AccountInfo], data: &[u8]) -> ProgramResult {
    let it = &mut accounts.iter();
    let manifest = next_account_info(it)?;
    let subject = next_account_info(it)?;
    let subject_data = next_account_info(it)?;
    let authority = next_account_info(it)?;
    let payer = next_account_info(it)?;
    let system = next_account_info(it)?;
    if *system.key != system_program::id() || !payer.is_signer {
        return Err(ManifestError::NotSigner.into());
    }
    let args = decode_write(data)?;
    let (expected, bump) = manifest_address(subject.key, program_id);
    if *manifest.key != expected {
        return Err(ManifestError::WrongManifestAddress.into());
    }
    let already = manifest.lamports() > 0 && manifest.owner == program_id;
    let written_by = authorize(
        &args,
        subject.key,
        subject.owner,
        &subject.try_borrow_data()?,
        subject_data.key,
        subject_data.owner,
        &subject_data.try_borrow_data()?,
        authority.key,
        authority.is_signer,
        already,
    )?;
    let bytes = encode_account(subject.key, &args, &written_by, Clock::get()?.unix_timestamp);
    let rent = Rent::get()?.minimum_balance(bytes.len());
    let seeds: &[&[u8]] = &[SEED, subject.key.as_ref(), &[bump]];
    if manifest.lamports() == 0 {
        invoke_signed(
            &system_instruction::create_account(payer.key, manifest.key, rent, bytes.len() as u64, program_id),
            &[payer.clone(), manifest.clone(), system.clone()],
            &[seeds],
        )?;
    } else {
        if manifest.owner != program_id {
            return Err(ManifestError::WrongManifestAddress.into());
        }
        if manifest.lamports() < rent {
            invoke(&system_instruction::transfer(payer.key, manifest.key, rent - manifest.lamports()), &[payer.clone(), manifest.clone(), system.clone()])?;
        }
        manifest.resize(bytes.len())?;
    }
    manifest.try_borrow_mut_data()?.copy_from_slice(&bytes);
    msg!("powers manifest written for {} by {}", subject.key, written_by);
    Ok(())
}
