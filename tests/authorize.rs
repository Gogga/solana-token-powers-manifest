// The checks of the rule manifest program, run on the host: who may write, the binding to the deployed slot, the
// immutable case, and the encodings a client must reproduce.
use rule_manifest::*;
use solana_program::{bpf_loader_upgradeable, pubkey::Pubkey};

fn args(kind: u8, slot: u64) -> WriteArgs {
    WriteArgs { subject_kind: kind, code_hash: [7; 32], deploy_slot: slot, content_hash: [9; 32], uri: b"https://example.org/manifest.json".to_vec(), inline: b"{\"rule_manifest\":1}".to_vec() }
}
fn program_account(pd: &Pubkey) -> Vec<u8> {
    let mut v = 2u32.to_le_bytes().to_vec();
    v.extend_from_slice(pd.as_ref());
    v
}
fn programdata(slot: u64, auth: Option<&Pubkey>) -> Vec<u8> {
    let mut v = 3u32.to_le_bytes().to_vec();
    v.extend_from_slice(&slot.to_le_bytes());
    match auth {
        Some(a) => { v.push(1); v.extend_from_slice(a.as_ref()); }
        None => { v.push(0); v.extend_from_slice(&[0; 32]); }
    }
    v.extend_from_slice(&[0xAB; 100]); // the code
    v
}
fn mint(auth: Option<&Pubkey>) -> Vec<u8> {
    let mut v = vec![0u8; 82];
    if let Some(a) = auth { v[0..4].copy_from_slice(&1u32.to_le_bytes()); v[4..36].copy_from_slice(a.as_ref()); }
    v
}

#[test]
fn a_program_upgrade_authority_writes_for_the_deployed_slot() {
    let (prog, pd, vault) = (Pubkey::new_unique(), Pubkey::new_unique(), Pubkey::new_unique());
    let l = bpf_loader_upgradeable::id();
    let ok = authorize(&args(0, 425_480_485), &prog, &l, &program_account(&pd), &pd, &l, &programdata(425_480_485, Some(&vault)), &vault, true, false);
    assert_eq!(ok, Ok(vault));
    // another signer
    let x = Pubkey::new_unique();
    assert_eq!(authorize(&args(0, 425_480_485), &prog, &l, &program_account(&pd), &pd, &l, &programdata(425_480_485, Some(&vault)), &x, true, false), Err(ManifestError::NotTheAuthority));
    // the code was redeployed: a manifest for the old slot is refused
    assert_eq!(authorize(&args(0, 425_480_485), &prog, &l, &program_account(&pd), &pd, &l, &programdata(430_000_000, Some(&vault)), &vault, true, false), Err(ManifestError::WrongDeploySlot));
    // a ProgramData that is not the program's
    let other = Pubkey::new_unique();
    assert_eq!(authorize(&args(0, 1), &prog, &l, &program_account(&pd), &other, &l, &programdata(1, Some(&vault)), &vault, true, false), Err(ManifestError::WrongProgramData));
    // not signed
    assert_eq!(authorize(&args(0, 1), &prog, &l, &program_account(&pd), &pd, &l, &programdata(1, Some(&vault)), &vault, false, false), Err(ManifestError::NotSigner));
}

#[test]
fn an_immutable_program_gets_one_manifest_by_anyone_and_never_another() {
    let (prog, pd, anyone) = (Pubkey::new_unique(), Pubkey::new_unique(), Pubkey::new_unique());
    let l = bpf_loader_upgradeable::id();
    assert_eq!(authorize(&args(0, 5), &prog, &l, &program_account(&pd), &pd, &l, &programdata(5, None), &anyone, true, false), Ok(anyone));
    assert_eq!(authorize(&args(0, 5), &prog, &l, &program_account(&pd), &pd, &l, &programdata(5, None), &anyone, true, true), Err(ManifestError::ImmutableAlreadyWritten));
}

#[test]
fn a_mint_authority_writes_for_its_mint_and_nobody_else_does() {
    let (m, auth, other) = (Pubkey::new_unique(), Pubkey::new_unique(), Pubkey::new_unique());
    for owner in [TOKEN, TOKEN_2022] {
        assert_eq!(authorize(&args(1, 0), &m, &owner, &mint(Some(&auth)), &m, &owner, &mint(Some(&auth)), &auth, true, false), Ok(auth));
        assert_eq!(authorize(&args(1, 0), &m, &owner, &mint(Some(&auth)), &m, &owner, &mint(Some(&auth)), &other, true, false), Err(ManifestError::NotTheAuthority));
    }
    let not_token = Pubkey::new_unique();
    assert_eq!(authorize(&args(1, 0), &m, &not_token, &mint(Some(&auth)), &m, &not_token, &mint(Some(&auth)), &auth, true, false), Err(ManifestError::NotAMint));
    // a program's account passed as a mint is refused
    let l = bpf_loader_upgradeable::id();
    assert_eq!(authorize(&args(1, 0), &m, &l, &mint(Some(&auth)), &m, &l, &mint(Some(&auth)), &auth, true, false), Err(ManifestError::NotAMint));
}

#[test]
fn the_instruction_round_trips_and_refuses_trailing_or_oversized_data() {
    let a = args(0, 42);
    let d = encode_write(&a);
    assert_eq!(decode_write(&d), Ok(a.clone()));
    let mut longer = d.clone();
    longer.push(0);
    assert_eq!(decode_write(&longer), Err(ManifestError::BadInstruction));
    let mut big = a.clone();
    big.uri = vec![b'x'; MAX_URI + 1];
    assert_eq!(decode_write(&encode_write(&big)), Err(ManifestError::TooLarge));
    assert_eq!(decode_write(&[1]), Err(ManifestError::BadInstruction));
}

#[test]
fn the_account_layout_is_the_srfc_table() {
    let (s, w) = (Pubkey::new_unique(), Pubkey::new_unique());
    let a = args(1, 9);
    let b = encode_account(&s, &a, &w, 1_796_000_000);
    assert_eq!(&b[0..8], b"RULEMAN1");
    assert_eq!(b[8], 1);
    assert_eq!(&b[9..41], s.as_ref());
    assert_eq!(b[41], 1);
    assert_eq!(&b[42..74], &[7; 32]);
    assert_eq!(u64::from_le_bytes(b[74..82].try_into().unwrap()), 9);
    assert_eq!(&b[82..114], w.as_ref());
    assert_eq!(i64::from_le_bytes(b[114..122].try_into().unwrap()), 1_796_000_000);
    assert_eq!(&b[122..154], &[9; 32]);
    let ul = u16::from_le_bytes(b[154..156].try_into().unwrap()) as usize;
    assert_eq!(&b[156..156 + ul], a.uri.as_slice());
}

#[test]
fn the_manifest_address_is_per_subject() {
    let pid = Pubkey::new_unique();
    let (a, _) = manifest_address(&Pubkey::new_unique(), &pid);
    let (b, _) = manifest_address(&Pubkey::new_unique(), &pid);
    assert_ne!(a, b);
}

/// The same bytes the TypeScript client makes (test/rule-manifest.test.ts reads this file too).
#[test]
fn the_shared_vector_matches() {
    let v: String = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/vector.json")).unwrap();
    let field = |k: &str| -> String { let i = v.find(&format!("\"{k}\": \"")).unwrap() + k.len() + 5; v[i..i + v[i..].find('"').unwrap()].to_string() };
    let hex = |b: &[u8]| b.iter().map(|x| format!("{x:02x}")).collect::<String>();
    let subject = Pubkey::new_from_array([1; 32]);
    let writer = Pubkey::new_from_array([2; 32]);
    let a = WriteArgs { subject_kind: 0, code_hash: [0x5f; 32], deploy_slot: 425_480_485, content_hash: [0x11; 32], uri: b"https://example.org/m.json".to_vec(), inline: b"{}".to_vec() };
    assert_eq!(hex(&encode_write(&a)), field("instruction"));
    assert_eq!(hex(&encode_account(&subject, &a, &writer, 1_796_000_000)), field("account"));
}
