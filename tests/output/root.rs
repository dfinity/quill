use std::io::Write;

use tempfile::NamedTempFile;

use crate::{
    escape_p, ledger_compatible, quill, quill_authed, quill_command, quill_query,
    quill_query_authed, quill_send, quill_sns, OutputExt,
};

// Uncomment tests on next ledger app update
ledger_compatible![
    account_balance,
    claim_neurons,
    list_neurons,
    neuron_stake,
    public_ids,
    transfer,
    transfer_icrc1,
];

#[test]
fn account_balance() {
    quill_query("account-balance ec0e2456fb9ff6c80f1d475b301d9b2ab873612f96e7fd74e7c0c0b2d58e6693")
        .diff("account_balance/simple.txt");

    quill_query_authed("account-balance").diff("account_balance/authed.txt");

    quill_query(
        "account-balance bz3ru-7uwvd-5yubs-mc75n-pbtpy-rz4bh-detlt-qmrls-sprg2-g7vmz-mqe-ce6fvoi.1",
    )
    .diff("account_balance/icrc1.txt")
}

#[test]
fn claim_neurons() {
    quill_send("claim-neurons").diff("claim_neurons/simple.txt");
}

#[test]
fn get_neuron_info() {
    quill_query("get-neuron-info 22174").diff("get_neuron_info/simple.txt");
}

#[test]
fn get_proposal_info() {
    quill_query("get-proposal-info 22174").diff("get_proposal_info/simple.txt");
}

#[test]
fn list_neurons() {
    quill_send("list-neurons").diff("list_neurons/simple.txt");
    quill_send("list-neurons 123 456 789").diff("list_neurons/many.txt");
}

#[test]
fn list_proposals() {
    quill_query("list-proposals").diff("list_proposals/simple.txt");
}

#[test]
fn neuron_stake() {
    quill_send("neuron-stake --amount 12 --from-subaccount 01 --nonce 777")
        .diff("neuron_stake/with_nonce.txt");
    quill_send("neuron-stake --amount 12 --name myNeuron").diff("neuron_stake/with_name.txt");
    quill_send("neuron-stake --name myNeuron --already-transferred")
        .diff("neuron_stake/stake_only.txt");
}

#[test]
fn generate() {
    let pem = NamedTempFile::new().unwrap();
    let seed = NamedTempFile::new().unwrap();
    quill(&format!(
        r#"generate --phrase "tornado allow zero warm have deer wool finish tiger ski dynamic strong"
             --seed-file {seed} --overwrite-seed-file --pem-file {pem} --overwrite-pem-file --storage-mode plaintext"#,
        seed = escape_p(&seed),
        pem = escape_p(&pem),
    )).assert_success();
    quill(&format!("public-ids --pem-file {}", escape_p(&pem))).diff_s(
        b"\
Principal id: beckf-r6bg7-t6ju6-s7k45-b5jtj-mcm57-zjaie-svgrr-7ekzs-55v75-sae
Legacy account id: ffc463646a2c92dce58d1179d26c64d4ccbaf1079a6edc5628cedc0d4b3b1866",
    );
    quill(&format!(
        "generate --pem-file {pem} --overwrite-pem-file",
        pem = escape_p(&pem)
    ))
    .diff_err("generate/no_password.txt");
    let mut good_password = NamedTempFile::new().unwrap();
    good_password
        .write_all(b"correct horse battery staple")
        .unwrap();
    let mut bad_password = NamedTempFile::new().unwrap();
    bad_password.write_all(b"hunter2").unwrap();
    quill(&format!(
        "generate --pem-file {pem} --overwrite-pem-file --password-file {good_password}",
        pem = escape_p(&pem),
        good_password = escape_p(&good_password)
    ))
    .assert_success();
    quill(&format!(
        "generate --pem-file {pem} --overwrite-pem-file --password-file {bad_password}",
        pem = escape_p(&pem),
        bad_password = escape_p(&bad_password)
    ))
    .diff_err("base_command/bad_password.txt");
    quill(&format!(
        "public-ids --pem-file {pem}",
        pem = escape_p(&pem)
    ))
    .diff_err("base_command/need_password.txt");
    quill(&format!(
        "public-ids --pem-file {pem} --password-file {pem}",
        pem = escape_p(&pem),
    ))
    .assert_err();
    quill(&format!(
        "public-ids --pem-file {pem} --password-file {pass}",
        pem = escape_p(&pem),
        pass = escape_p(&good_password)
    ))
    .assert_success();
}

#[cfg(unix)]
#[test]
fn generate_secret_files() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    let dir = tempfile::tempdir().unwrap();
    let pem = dir.path().join("identity.pem");
    let seed = dir.path().join("seed.txt");
    let generate = format!(
        "generate --storage-mode plaintext --pem-file {pem} --seed-file {seed}",
        pem = escape_p(&pem),
        seed = escape_p(&seed),
    );
    quill(&generate).assert_success();
    for file in [&pem, &seed] {
        let mode = std::fs::metadata(file).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600, "{}", file.display());
    }
    // Overwriting keeps owner-only permissions.
    quill(&format!(
        "{generate} --overwrite-pem-file --overwrite-seed-file"
    ))
    .assert_success();
    assert_eq!(
        std::fs::metadata(&pem).unwrap().permissions().mode() & 0o777,
        0o600
    );
    // A dangling symlink at the output path is not followed, with or without overwrite.
    std::fs::remove_file(&pem).unwrap();
    std::fs::remove_file(&seed).unwrap();
    let target = dir.path().join("target.pem");
    symlink(&target, &pem).unwrap();
    quill(&generate).assert_err();
    quill(&format!("{generate} --overwrite-pem-file")).assert_err();
    assert!(!target.exists());
    // A rejected PEM path must not clobber an existing seed file, even with overwrite flags.
    std::fs::write(&seed, "original seed").unwrap();
    quill(&format!(
        "{generate} --overwrite-pem-file --overwrite-seed-file"
    ))
    .assert_err();
    assert_eq!(std::fs::read_to_string(&seed).unwrap(), "original seed");
    assert!(!target.exists());
}

#[test]
fn public_ids() {
    quill_authed("public-ids").diff("public_ids/basic.txt");
    quill_authed("public-ids --subaccount 010203").diff("public_ids/with_subaccount.txt");
    quill(
        "public-ids --principal-id 44mwt-bq3um-tqicz-bwhad-iipx4-6wzex-olvaj-z63bj-wkelv-xoua3-rqe",
    )
    .diff_s(
        b"\
Principal id: 44mwt-bq3um-tqicz-bwhad-iipx4-6wzex-olvaj-z63bj-wkelv-xoua3-rqe
Legacy account id: fe09de27b0fc2f9541f6e24ae41d0652aab116212dec7f75f0d502417539e6d4",
    );
    let mut seed = NamedTempFile::new().unwrap();
    seed.write_all(
        b"\
-----BEGIN EC PRIVATE KEY-----
MHQCAQEEIIb7zeOCb1+GCE3/zikHvfpNsLEyD/lD7dEDEdkV6Rs9oAcGBSuBBAAK
oUQDQgAEKmH3zLC+gmKTJr9MRsGpNWzXIAyHf/YUPoFymekUh/3KEEmj3Ut+RbrO
RJt7Z+jd+BKc8GEzTfxhNW2KtBkLdA==
-----END EC PRIVATE KEY-----",
    )
    .unwrap();
    quill(&format!(
        "public-ids --genesis-dfn --pem-file {}",
        escape_p(&seed)
    ))
    .diff_s(
        b"\
Principal id: 5lfph-rgykk-rizf2-kw7bi-52qsm-j44vi-2c7fu-kmpym-ohxe2-upuuw-oae
Legacy account id: e4f68df16f65a47e15acdd6089ca9f2a357b3c0f3b0a53f7bc060af350cb560f
DFN address: f452d283ff8381b9ca3cfa3cbc32e45177ea3ee6",
    );
}

#[test]
fn node_provider() {
    quill_send("replace-node-provider-id --node-operator-id fdsgv-62ihb-nbiqv-xgic5-iefsv-3cscz-tmbzv-63qd5-vh43v-dqfrt-pae --node-provider-id pnf55-r7gzn-s3oqn-ah2v7-r6b63-a2ma2-wyzhb-dzbwb-sghid-lzcxh-4ae")
        .diff("node_provider/replace.txt");
    quill_send("update-node-provider --reward-account ec0e2456fb9ff6c80f1d475b301d9b2ab873612f96e7fd74e7c0c0b2d58e6693")
        .diff("node_provider/update.txt");
}

#[test]
fn transfer() {
    quill_send("transfer 345f723e9e619934daac6ae0f4be13a7b0ba57d6a608e511a00fd0ded5866752 --amount 0.000123")
        .diff("transfer/simple.txt");
    quill_send("transfer 345f723e9e619934daac6ae0f4be13a7b0ba57d6a608e511a00fd0ded5866752 --amount 0.123456")
        .diff("transfer/e8s.txt");
    quill_send("transfer 345f723e9e619934daac6ae0f4be13a7b0ba57d6a608e511a00fd0ded5866752 --from-subaccount 01 --amount 0.0000000999999")
        .diff("transfer/e8s-2.txt");
    quill_send("transfer 345f723e9e619934daac6ae0f4be13a7b0ba57d6a608e511a00fd0ded5866752 --amount 1.23456")
        .diff("transfer/icp-and-e8s.txt");
    quill_send("transfer 345f723e9e619934daac6ae0f4be13a7b0ba57d6a608e511a00fd0ded5866752 --amount 123.0456 --fee 0.0023")
        .diff("transfer/with-fees.txt");
    quill_send("transfer 345f723e9e619934daac6ae0f4be13a7b0ba57d6a608e511a00fd0ded5866752 --amount 123.0456 --fee 0.0023 --memo 777")
        .diff("transfer/with-fees-and-memo.txt");
}

#[test]
fn transfer_icrc1() {
    quill_send("transfer bz3ru-7uwvd-5yubs-mc75n-pbtpy-rz4bh-detlt-qmrls-sprg2-g7vmz-mqe-ce6fvoi.1 --amount 12")
        .diff("transfer/icrc1.txt");
}

/// A file whose second message carries the first message's status query must be rejected
/// before anything is sent, not after the first message has gone out.
#[test]
fn send_rejects_crossed_request_status_before_sending() {
    let sign = |amount: &str| -> serde_json::Value {
        let out = quill_authed(&format!(
            "transfer 345f723e9e619934daac6ae0f4be13a7b0ba57d6a608e511a00fd0ded5866752 --amount {amount}"
        ));
        out.assert_success();
        let mut msgs: Vec<serde_json::Value> = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(msgs.len(), 1);
        msgs.remove(0)
    };
    let a = sign("10");
    let b = sign("1");
    let crossed = serde_json::json!([
        b,
        { "ingress": a["ingress"], "request_status": b["request_status"] },
    ]);

    let mut send = quill_command()
        .args(["send", "--dry-run", "-y", "-"])
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    send.stdin
        .take()
        .unwrap()
        .write_all(crossed.to_string().as_bytes())
        .unwrap();
    let out = send.wait_with_output().unwrap();

    assert!(!out.status.success(), "crossed request status accepted");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("Message 2 of 2"), "{stderr}");
    assert!(stderr.contains("tampered"), "{stderr}");
    assert!(!stdout.contains("Sending message"), "{stdout}");
}

#[test]
fn ledger_fail_early() {
    quill("replace-node-provider-id --ledger --node-operator-id fdsgv-62ihb-nbiqv-xgic5-iefsv-3cscz-tmbzv-63qd5-vh43v-dqfrt-pae \
            --node-provider-id pnf55-r7gzn-s3oqn-ah2v7-r6b63-a2ma2-wyzhb-dzbwb-sghid-lzcxh-4ae")
        .diff_err("ledger_incompatible/by_function.txt");
    quill_sns("sns new-sale-ticket --ledger --amount-icp-e8s 100000 --subaccount e000d80101")
        .diff_err("ledger_incompatible/by_command.txt");
    quill("neuron-manage 1 --ledger --disburse-maturity")
        .diff_err("ledger_incompatible/by_flag.txt");
}

/// The method name of a message is shown for review before it is sent. A tampered file
/// must not be able to use it to drive the terminal, e.g. to clear the screen.
#[test]
fn send_escapes_method_name() {
    let out = quill_authed(
        "transfer 345f723e9e619934daac6ae0f4be13a7b0ba57d6a608e511a00fd0ded5866752 --amount 1",
    );
    out.assert_success();
    let msgs: Vec<serde_json::Value> = serde_json::from_slice(&out.stdout).unwrap();
    let mut ingress = msgs[0]["ingress"].clone();

    let content = hex::decode(ingress["content"].as_str().unwrap()).unwrap();
    let mut envelope: serde_cbor::Value = serde_cbor::from_slice(&content).unwrap();
    let serde_cbor::Value::Map(envelope_map) = &mut envelope else {
        panic!("envelope is not a map")
    };
    let Some(serde_cbor::Value::Map(content_map)) =
        envelope_map.get_mut(&serde_cbor::Value::Text("content".into()))
    else {
        panic!("envelope has no content map")
    };
    content_map.insert(
        serde_cbor::Value::Text("method_name".into()),
        serde_cbor::Value::Text("m\x1b[2J\x1b]52;c;AAAA\x07\r\u{202e}x".into()),
    );
    ingress["content"] = hex::encode(serde_cbor::to_vec(&envelope).unwrap()).into();

    let mut send = quill_command()
        .args(["send", "--dry-run", "-y", "-"])
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    send.stdin
        .take()
        .unwrap()
        .write_all(ingress.to_string().as_bytes())
        .unwrap();
    let out = send.wait_with_output().unwrap();
    out.assert_success();

    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(
        !stdout
            .chars()
            .any(|c| (c.is_control() && c != '\n') || c == '\u{202e}'),
        "{stdout:?}"
    );
    assert!(
        stdout.contains(r"Method name: m\u{1b}[2J\u{1b}]52;c;AAAA\u{7}\u{d}\u{202e}x"),
        "{stdout}"
    );
}
