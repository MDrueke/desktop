use super::*;

/// A message with a text part and a file, as a mail app saves it.
const RAW: &str = "From: Ana Lima <ana@example.com>\r\n\
To: Ben <ben@example.com>, Cy <cy@example.com>\r\n\
Subject: Plans for Friday\r\n\
Date: Fri, 18 Dec 2026 10:00:00 +0000\r\n\
Message-ID: <plans-1@example.com>\r\n\
MIME-Version: 1.0\r\n\
Content-Type: multipart/mixed; boundary=\"b1\"\r\n\
\r\n\
--b1\r\n\
Content-Type: text/plain; charset=utf-8\r\n\
\r\n\
Lunch at noon?\r\n\
--b1\r\n\
Content-Type: text/plain; name=\"menu.txt\"\r\n\
Content-Disposition: attachment; filename=\"menu.txt\"\r\n\
\r\n\
Soup\r\n\
--b1--\r\n";

/// A folder of the test's own, emptied first.
fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nimbra-eml-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[cfg(unix)]
#[test]
fn only_a_full_path_or_file_link_to_an_eml_file_is_taken() {
    assert!(is_eml_arg("/home/ana/Downloads/Plans.eml"));
    assert!(is_eml_arg("/home/ana/Plans.EML"));
    assert_eq!(
        path_of("file:///home/ana/My%20mail/Plans.eml"),
        Some(PathBuf::from("/home/ana/My mail/Plans.eml"))
    );
    assert!(is_eml_arg("file://localhost/tmp/a.eml"));
    for arg in [
        "Plans.eml",
        "./Plans.eml",
        "/home/ana/Plans.txt",
        "/home/ana/Plans.eml.exe",
        "/home/ana/eml",
        "file://server.example/share/a.eml",
        "https://example.com/a.eml",
        "mailto:a@b.c",
        "--at-login",
        "",
    ] {
        assert!(!is_eml_arg(arg), "{arg}");
    }
    let long = format!("/{}.eml", "a".repeat(PATH_MOST));
    assert!(!is_eml_arg(&long));
}

#[test]
fn a_saved_email_reads_as_a_conversation_of_one() {
    let key = "file:/tmp/Plans.eml";
    let mail = mail_of(RAW.as_bytes(), key).expect("an email");
    assert_eq!(mail.id.as_deref(), Some(key));
    assert!(is_file_mail(&mail));
    assert!(mail.loaded);
    assert_eq!(mail.subject, "Plans for Friday");
    assert_eq!(mail.header.from.address, "ana@example.com");
    assert_eq!(mail.header.message_id, "<plans-1@example.com>");
    assert!(mail.earlier.is_empty());
    assert_eq!(mail.has_attachments, Some(true));
    let [file] = mail.header.attachments.as_slice() else {
        panic!("one file: {:?}", mail.header.attachments.len());
    };
    assert_eq!(file.name, "menu.txt");
    // Its file comes from its own bytes, under its key.
    assert_eq!(file.message_id, key);
    // A reply answers it by its Message-ID, in no account's thread.
    let (to, reply) = mail.reply.as_ref().expect("an answer");
    assert_eq!(to, "ana@example.com");
    assert_eq!(reply.message_id, "<plans-1@example.com>");
    assert!(reply.thread_id.is_empty());
    // No one vouches for its sender.
    assert_ne!(mail.authenticity, mail::Authenticity::Pass);
}

#[test]
fn what_is_not_an_email_is_not_opened() {
    assert!(mail_of(b"Just some notes\nabout Friday\n", "file:/tmp/notes.eml").is_none());
    assert!(mail_of(b"", "file:/tmp/empty.eml").is_none());
}

#[test]
fn its_files_and_source_come_from_its_own_bytes() {
    let key = "file:/tmp/files-test.eml";
    let mail = mail_of(RAW.as_bytes(), key).unwrap();
    assert!(attachment(key, "0").is_none(), "nothing before it is kept");
    keep(key, Arc::new(RAW.as_bytes().to_vec()));
    let id = &mail.header.attachments[0].attachment_id;
    assert_eq!(attachment(key, id).as_deref(), Some(&b"Soup"[..]));
    assert_eq!(
        attachment(key, mail::ORIGINAL).as_deref(),
        Some(RAW.as_bytes())
    );
    forget(key);
    assert!(raw_of(key).is_none());
}

#[test]
fn a_file_is_read_whole_and_a_folder_is_not() {
    let dir = folder("read");
    let path = dir.join("Plans.eml");
    std::fs::write(&path, RAW).unwrap();
    assert_eq!(read(&path).unwrap(), RAW.as_bytes());
    assert_eq!(read(&dir), Err(Unread::Missing));
    assert_eq!(read(&dir.join("gone.eml")), Err(Unread::Missing));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_file_too_big_to_be_an_email_is_not_read() {
    let dir = folder("big");
    let path = dir.join("big.eml");
    let file = std::fs::File::create(&path).unwrap();
    // Sparse: as big as that without writing it.
    file.set_len(MOST_BYTES + 1).unwrap();
    assert_eq!(read(&path), Err(Unread::TooBig));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn an_attached_message_comes_from_the_account_of_its_email() {
    let file = key_for_path(Path::new("/home/ana/Plans.eml"));
    let attached = key_for_attached("a2", "m1", "2");
    assert_eq!(account_of(&file), None);
    assert_eq!(account_of(&attached), Some("a2"));
    // One attached to it in turn, opened with another account shown.
    assert_eq!(
        account_of(&key_for_attached("a1", &attached, "3")),
        Some("a2")
    );
    assert_eq!(account_of(&key_for_attached("a1", &file, "3")), None);
}

#[test]
fn an_attached_message_is_known_by_its_type_or_its_name() {
    assert!(is_message("Forwarded message", "message/rfc822"));
    assert!(is_message("Plans.eml", "application/octet-stream"));
    assert!(is_message("PLANS.EML", ""));
    assert!(!is_message("Plans.pdf", "application/pdf"));
    assert!(!is_message("eml", "text/plain"));
}
