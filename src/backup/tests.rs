use super::*;
use crate::{App, Entry, Msg, Reference};
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let p = crate::test_support::temp_dir("eso14");
        Self(p)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn sample(root: &Path) -> Value {
    let mut v = crate::setup::fresh();
    let file = json!({"name":"Test.LOG","id":"att_1","nativeFile":true,"caption":"Keep"});
    for d in ["journal-v1/files", "notes-v1/files", "notes-v1/images"] {
        fs::create_dir_all(root.join(d)).unwrap();
    }
    fs::write(root.join("journal-v1/files/att_1.log"), b"damage").unwrap();
    fs::write(root.join("notes-v1/files/att_1.log"), b"guide").unwrap();
    fs::write(root.join("notes-v1/images/i123.png"), crate::ICON).unwrap();
    v["playerTests"] = json!([{"id":"p","attachments":[file]}]);
    v["companionTests"] = json!([{"id":"c","attachments":[file]}]);
    v["notes"] = json!([{"id":"n","title":"Test","nativeDoc":[["\n",{"bold":false,"italic":false,"underline":false,"strike":false,"size":17,"color":0,"font":0,"link":""},{"image":"i123","kind":0,"align":0,"gap":0,"indent":0}]],"attachments":[file]}]);
    v
}
fn start(p: &Path) -> (Store, Reference) {
    let mut r = Reference {
        data: Value::Null,
        origin: String::new(),
        warning: String::new(),
    };
    let mut s = Store::open(p.join(WORK), &mut r);
    s.start(&mut r, crate::setup::fresh()).unwrap();
    (s, r)
}
#[test]
fn tauri_archive_migration() {
    let dir = Temp::new();
    let path = dir.0.join("tauri.zip");
    let mut input = Files::new();
    let mut v = crate::setup::fresh();
    for (key, folder) in [
        ("notes", "notes"),
        ("playerTests", "testing-journal"),
        ("companionTests", "testing-journal"),
    ] {
        let b = key.as_bytes().to_vec();
        v[key] = json!([{"id":key,"title":"Keep","attachments":[{"id":"old","name":"Parse.LOG","size":b.len(),"caption":"Results"}]}]);
        input.insert(format!("attachments/{folder}/{key}/old.log"), b);
    }
    v["settings"]["showBottomNavigation"] = json!(true);
    input.insert("app-data.json".into(), encode(&v).unwrap());
    let entries = input
        .iter()
        .map(|(path, b)| json!({"path":path,"size":b.len(),"sha256":hash(b)}))
        .collect::<Vec<_>>();
    let mut manifest = json!({"format":"eso-command-center-backup","format_version":1,"data_schema_version":1,"files":entries});
    for valid in [true, false] {
        if !valid {
            manifest["files"][1]["sha256"] = json!("0".repeat(64));
        }
        let mut z = ZipWriter::new(File::create(&path).unwrap());
        let opts =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        z.start_file("manifest.json", opts).unwrap();
        z.write_all(&encode(&manifest).unwrap()).unwrap();
        for (key, b) in &input {
            z.start_file(key, opts).unwrap();
            z.write_all(b).unwrap()
        }
        z.finish().unwrap();
        if !valid {
            assert!(prepare(&path, false).unwrap_err().contains("integrity"));
            break;
        }
        let plan = prepare(&path, false).unwrap();
        assert!(plan.planner.is_none());
        assert_eq!(plan.media.len(), 3);
        let (store, r) = start(&dir.0);
        let planner = Planner {
            deleted: vec![],
            tasks: vec![Entry {
                title: "Keep".into(),
                done: false,
            ..Entry::default()
            }],
        };
        planner.save(&dir.0.join(PLAN)).unwrap();
        install(&store, &r.data, &planner, &plan).unwrap();
        assert_eq!(Planner::load(&dir.0.join(PLAN)).unwrap(), planner);
        let saved = checked(&fs::read(store.path).unwrap()).unwrap();
        for (k, base) in [
            ("notes", "notes-v1"),
            ("playerTests", "journal-v1"),
            ("companionTests", "journal-v1"),
        ] {
            let a = &saved[k][0]["attachments"][0];
            assert_eq!(a["nativeFile"], true);
            assert_eq!(a["caption"], "Results");
            assert_eq!(
                fs::read_to_string(
                    files::attachment_path(&dir.0.join(base), a, None, "").unwrap()
                )
                .unwrap(),
                k
            );
        }
    }
}
#[test]
fn zip_move_and_undo_after_save() {
    let src = Temp::new();
    let dest = Temp::new();
    let root = &dest.0;
    let p = root.join("moved.zip");
    let v = sample(&src.0);
    let checklist = Planner {
        deleted: vec![],
        tasks: vec![Entry {
            title: "Check".into(),
            done: true,
            ..Entry::default()
        }],
    };
    export(&src.0, &p, v, Some(&checklist)).unwrap();
    drop(src);
    let pending = prepare(&p, false).unwrap();
    assert_eq!(pending.media.len(), 3);
    let (mut store, mut r) = start(root);
    install(&store, &r.data, &Planner::default(), &pending).unwrap();
    assert_eq!(Planner::load(&root.join(PLAN)).unwrap(), checklist);
    store = Store::open(root.join(WORK), &mut r);
    for (k, d, bytes) in [
        ("notes", "notes-v1", "guide"),
        ("playerTests", "journal-v1", "damage"),
        ("companionTests", "journal-v1", "damage"),
    ] {
        let a = &r.data[k][0]["attachments"][0];
        assert_eq!(
            fs::read_to_string(files::attachment_path(&root.join(d), a, None, "").unwrap())
                .unwrap(),
            bytes
        );
        assert_eq!(a["caption"], "Keep");
    }
    let img = r.data["notes"][0]["nativeDoc"][0][2]["image"]
        .as_str()
        .unwrap();
    assert_eq!(
        fs::read(root.join(format!("notes-v1/images/{img}.png"))).unwrap(),
        crate::ICON
    );
    let mut edit = r.data.clone();
    edit["settings"]["edited"] = json!(true);
    store.commit(&mut r, edit).unwrap();
    let undo = prepare(&root.join(UNDO), true).unwrap();
    install(&store, &r.data, &checklist, &undo).unwrap();
    assert!(!root.join(UNDO).exists());
    assert_eq!(Planner::load(&root.join(PLAN)).unwrap(), Planner::default());
    assert_eq!(
        checked(&fs::read(root.join(WORK)).unwrap()).unwrap()["notes"],
        json!([])
    );
}
#[test]
fn json_no_media_or_overwrite() {
    let t = Temp::new();
    let p = t.0.join("save.json");
    let v = sample(&t.0);
    export(&t.0, &p, v.clone(), None).unwrap();
    assert!(export(&t.0, &p, crate::setup::fresh(), None).is_err());
    let x = prepare(&p, false).unwrap();
    assert!(x.planner.is_none());
    assert_eq!(x.data["notes"][0]["nativeDoc"][0][2]["image"], "");
    for k in ["notes", "playerTests", "companionTests"] {
        assert_eq!(x.data[k][0]["attachments"], json!([]));
    }
    assert_eq!(v["notes"][0]["attachments"][0]["id"], "att_1");
}
#[test]
fn imported_note_markup_stays_literal() {
    let t = Temp::new();
    let path = t.0.join("literal.zip");
    let mut v = sample(&t.0);
    let title = "<script>example</script> & quoted text";
    v["notes"][0]["title"] = json!(title);
    export(&t.0, &path, v, Some(&Planner::default())).unwrap();
    let prepared = prepare(&path, false).unwrap();
    assert_eq!(prepared.data["notes"][0]["title"], title);
}
#[test]
fn valid_checksums_do_not_authorize_unlinked_files() {
    let t = Temp::new();
    let path = t.0.join("extra.zip");
    let mut out = collect(&t.0, crate::setup::fresh(), Some(&Planner::default())).unwrap();
    out.remove("manifest.json");
    out.insert(
        format!("notes-v1/files/b{}.log", hash(b"placeholder")),
        b"placeholder".to_vec(),
    );
    let sums: BTreeMap<_, _> = out.iter().map(|(k, b)| (k, hash(b))).collect();
    let manifest = json!({"format":"eso-native-1","sha256":sums});
    out.insert("manifest.json".into(), encode(&manifest).unwrap());
    let mut z = ZipWriter::new(File::create(&path).unwrap());
    for (k, b) in out {
        z.start_file(k, SimpleFileOptions::default()).unwrap();
        z.write_all(&b).unwrap();
    }
    z.finish().unwrap();
    assert!(archive(&path).is_ok());
    assert_eq!(
        prepare(&path, false).unwrap_err(),
        "Unexpected file in backup."
    );
    assert!(!t.0.join("notes-v1").exists());
}
#[test]
fn linked_inputs_rejected() {
    #[cfg(unix)]
    {
        let t = Temp::new();
        let real = t.0.join("document.txt");
        let alias = t.0.join("alias.txt");
        fs::write(&real, "example").unwrap();
        std::os::unix::fs::symlink(&real, &alias).unwrap();
        assert!(load(&alias, 1024).is_err());
        assert!(crate::data::bounded(&alias, 1024).is_err());
    }
}
#[test]
fn backup_boundaries() {
    let t = Temp::new();
    let root = t.0.join("workspace");
    assert!(!outside_workspace(&root, &t.0.join("copy.zip")));
    fs::create_dir(&root).unwrap();
    assert!(outside_workspace(&root, &t.0.join("copy.zip")));
    assert!(!outside_workspace(&root, &root.join("copy.zip")));
    assert!(!allowed_entry("attachments/notes/a%20b/media.png"));
    let (a, _) = crate::data::temporary(&root.join("state.json")).unwrap();
    let (b, _) = crate::data::temporary(&root.join("state.json")).unwrap();
    assert_ne!(a, b);
}
#[test]
fn allowed_backup_entries_and_limits() {
    let id = format!("b{}", hash(b"sample"));
    assert!(allowed_entry(&format!("notes-v1/images/{id}.png")));
    assert!(allowed_entry(&format!("journal-v1/files/{id}.txt")));
    assert!(allowed_entry("attachments/notes/n_1/abc.png"));
    for key in [
        "unexpected.sh",
        "notes-v1/files/random.txt",
        "C:/temp/a.txt",
        "attachments/notes/abc/test.exe",
        "attachments/notes/abc/a:stream.txt",
        "notes-v1/images/image.svg",
        "workspace-v1.json/",
    ] {
        assert!(!allowed_entry(key));
    }
    assert!(read(&b"1234"[..], 3).is_err());
    assert_eq!(read(&b"123"[..], 3).unwrap(), b"123");
}
#[test]
fn verification_failure_never_publishes_or_leaves_a_temporary_file() {
    let dst = Temp::new();
    let path = dst.0.join("save.zip");
    let mut files = collect(&dst.0, crate::setup::fresh(), Some(&Planner::default())).unwrap();
    files.insert(WORK.into(), b"incomplete".to_vec());
    let error = publish_export(&path, files, None).unwrap_err();
    assert!(error.contains("verification failed"));
    assert_eq!(fs::read_dir(&dst.0).unwrap().count(), 0);
}

#[test]
fn transferred_file_diagnostics() {
    let tmp = Temp::new();
    let p = tmp.0.join("test.BIN");
    fs::write(&p, b"unrelated").unwrap();
    assert!(needs_password(&p).is_err());
    let mut zip = ZipWriter::new(std::io::Cursor::new(Vec::new()));
    zip.add_directory("private-folder/", SimpleFileOptions::default())
        .unwrap();
    let bytes = zip.finish().unwrap().into_inner();
    let error = parse_archive(std::io::Cursor::new(bytes)).unwrap_err();
    assert!(error.contains("Unexpected folder"));
    assert!(!error.contains("private-folder"));
}
#[test]
fn damaged_archive_and_unsafe_paths() {
    let t = Temp::new();
    let p = t.0.join("bad.zip");
    for name in ["../escape", "extra", "unexpected.sh"] {
        let mut out = collect(&t.0, crate::setup::fresh(), Some(&Planner::default())).unwrap();
        out.insert(name.into(), vec![1]);
        let mut z = ZipWriter::new(File::create(&p).unwrap());
        for (k, b) in out {
            z.start_file(k, SimpleFileOptions::default()).unwrap();
            z.write_all(&b).unwrap()
        }
        z.finish().unwrap();
        let error = prepare(&p, false).unwrap_err();
        assert!(!error.contains(name));
        assert!(error.contains(if name.starts_with("..") {
            "unsafe"
        } else {
            "Unexpected file"
        }));
    }
    assert!(!t.0.join("escape").exists());
}
#[test]
fn missing_media_stops_export() {
    let t = Temp::new();
    let p = t.0.join("save.zip");
    let v = sample(&t.0);
    fs::remove_file(t.0.join("journal-v1/files/att_1.log")).unwrap();
    assert!(export(&t.0, &p, v, Some(&Planner::default())).is_err());
    assert!(!p.exists());
}
#[test]
fn interrupted_transaction() {
    let t = Temp::new();
    let root = &t.0;
    let _ = start(root);
    let path = root.join(WORK);
    let b = fs::read(&path).unwrap();
    for digest in ["wrong".to_string(), hash(&b)] {
        atomic(&root.join(PENDING),&encode(&json!({"digest":digest,"before":{"workspace":crate::setup::fresh(),"planner":Planner::default()},"planner":Planner::default()})).unwrap()).unwrap();
        resume(&path).unwrap();
        assert!(!root.join(PENDING).exists());
        assert_eq!(root.join(UNDO).exists(), digest == hash(&b));
        assert_eq!(root.join(PLAN).exists(), digest == hash(&b));
    }
}
#[test]
fn sparse_json_can_restore() {
    let t = Temp::new();
    let src = t.0.join("minimal.json");
    fs::write(&src, br#"{"schemaVersion":1,"items":[],"characters":[]}"#).unwrap();
    let prepared = prepare(&src, false).unwrap();
    let (store, r) = start(&t.0);
    install(&store, &r.data, &Planner::default(), &prepared).unwrap();
    let v = checked(&fs::read(&store.path).unwrap()).unwrap();
    assert!(v.get("playerTests").is_none());
}
#[test]
fn reset_cancel_does_not_mutate() {
    let t = Temp::new();
    let (store, r) = start(&t.0);
    let mut app = App {
        page: 13,
        setup: None,
        store,
        reference: r,
        ..App::default()
    };
    let before = fs::read(&app.store.path).unwrap();
    let _ = app.update(Msg::Backup(Action::Reset));
    assert!(app.backups.pending.is_some());
    let _ = app.update(Msg::Backup(Action::Cancel));
    assert!(app.backups.pending.is_none());
    assert_eq!(fs::read(&app.store.path).unwrap(), before);
    assert!(!app.undo_path().exists());
}
#[test]
fn stale_workspace_rejected() {
    let t = Temp::new();
    let (store, r) = start(&t.0);
    let import = prepare(&store.path, false).unwrap();
    let mut v = r.data.clone();
    v["other"] = json!("changed");
    atomic(&store.path, &encode(&v).unwrap()).unwrap();
    assert!(install(&store, &r.data, &Planner::default(), &import).is_err());
    assert!(!t.0.join(UNDO).exists());
}

#[test]
fn linked_copy_preserves_records_and_copies_current_files() {
    let t = Temp::new();
    let (mut store, mut r) = start(&t.0);
    let mut data = sample(&t.0);
    for (key, _, _) in SOURCES {
        data[key][0]["attachments"][0]["nativeFile"] = json!(false);
    }
    store.commit(&mut r, data).unwrap();
    assert_eq!(linked_count(&r.data), 3);
    let calls = std::cell::Cell::new(0);
    assert!(copy_linked(&mut store, &mut r, |_| {
        calls.set(calls.get() + 1);
        if calls.get() == 1 {
            Ok(b"Test log".to_vec())
        } else {
            Err("Missing file".into())
        }
    })
    .is_err());
    let count = || fs::read_dir(t.0.join("notes-v1/files")).unwrap().count();
    let partial = count();
    assert_eq!(linked_count(&r.data), 3);
    assert_eq!(
        copy_linked(&mut store, &mut r, |_| Ok(b"Test log".to_vec())).unwrap(),
        3
    );
    assert_eq!(linked_count(&r.data), 0);
    assert_eq!(count(), partial);
    for (key, folder, _) in SOURCES {
        let a = &r.data[key][0]["attachments"][0];
        assert_eq!(a["caption"], "Keep");
        assert_eq!(
            fs::read(files::attachment_path(&t.0.join(folder), a, None, "").unwrap()).unwrap(),
            b"Test log"
        );
    }
}
#[test]
fn portable_exports_exclude_history() {
    let t = Temp::new();
    let mut v = sample(&t.0);
    v["nativePreviousNotes"] = json!([{"title":"OLD-TITLE-ONLY"}]);
    v["notes"][0]["originalContent"] = json!("OLD-BODY-ONLY");
    for (name, planner) in [
        ("private.zip", Some(Planner::default())),
        ("current.json", None),
    ] {
        let dest = t.0.join(name);
        export(&t.0, &dest, v.clone(), planner.as_ref()).unwrap();
        let prepared = prepare(&dest, false).unwrap();
        assert!(prepared.data["nativePreviousNotes"].is_null());
        assert!(prepared.data["notes"][0]["originalContent"].is_null());
        assert_eq!(prepared.data["notes"][0]["title"], "Test");
        assert_eq!(v["nativePreviousNotes"][0]["title"], "OLD-TITLE-ONLY");
    }
}
#[test]
fn stale_checklist_preserves_the_first_writer() {
    let t = Temp::new();
    let p = t.0.join(PLAN);
    let old = Planner::default();
    let mut first = old.clone();
    first.tasks.push(Entry {
        title: "First".into(),
        done: false,
            ..Entry::default()
    });
    first.save_checked(&p, &old).unwrap();
    assert!(old.save_checked(&p, &old).is_err());
    assert_eq!(Planner::load(&p).unwrap(), first);
    let (s, _) = start(&t.0);
    let _lock = s.lock().unwrap();
    assert!(old.save_checked(&p, &first).is_err());
}
#[test]
fn cleanup_only_clears_known_recovery_data() {
    let t = Temp::new();
    let (mut s, mut r) = start(&t.0);
    let mut v = sample(&t.0);
    v["nativePreviousNotes"] = json!([{"title":"Private"}]);
    s.commit(&mut r, v).unwrap();
    assert!(s.backup().exists());
    let other = t.0.join("notes-v1/unsaved-1.json");
    fs::write(&other, b"keep").unwrap();
    clear_history(&s, &mut r).unwrap();
    assert!(r.data["nativePreviousNotes"].is_null());
    assert!(!s.backup().exists());
    assert!(other.exists());
    assert!(t.0.join("journal-v1/files/att_1.log").exists());
    assert_eq!(r.data, checked(&fs::read(s.path).unwrap()).unwrap());
}
#[test]
fn save_and_backup_capacity_agree() {
    let t = Temp::new();
    let (mut s, mut r) = start(&t.0);
    let mut v = r.data.clone();
    v["items"] = Value::Array(
        (0..5001)
            .map(|i| json!({"id":i.to_string(),"type":"daily","title":"Test"}))
            .collect(),
    );
    assert!(s.commit(&mut r, v.clone()).is_err());
    assert!(validate(&v).is_err());
    assert!(capacity(&r.data, limit(WORK) + 1, None).is_err());
    v["items"].as_array_mut().unwrap().pop();
    s.commit(&mut r, v.clone()).unwrap();
    validate(&v).unwrap();
}
#[test]
fn malformed_settings_and_duplicate_build_ids_are_rejected() {
    let mut v = crate::setup::fresh();
    v["settings"]["nativeTaskFilters"] = json!(false);
    assert!(validate(&v).is_err());
    v["settings"]["nativeTaskFilters"] = json!({});
    v["companions"][0]["builds"] = json!([{"id":"b"},{"id":"b"}]);
    assert!(validate(&v).is_err());
    let t = Temp::new();
    let p = t.0.join("test");
    fs::write(&p, b"hello").unwrap();
    assert!(crate::data::bounded(&p, 4).is_err());
    assert_eq!(crate::data::bounded(&p, 5).unwrap(), b"hello");
}
#[test]
fn protected_round_trip_and_rejections() {
    let src = Temp::new();
    let dst = Temp::new();
    let path = dst.0.join("save.eccbackup");
    let phrase = "a very long passphrase ✨";
    let checklist = Planner {
        deleted: vec![],
        tasks: vec![Entry {
            title: "personal entry".into(),
            done: false,
            expanded: true,
            steps: vec![crate::data::Step{title:"Check gear".into(), done:true}],
            notes: "Offline notes".into(),
            due: "2026-12-01 15:30".into(),
            notified: true,
        }],
    };
    let mut sample=sample(&src.0);
    let mut cards=crate::routines::board(&sample).unwrap();
    cards[2].notes="Retain after restore".into();
    cards[2].activities[0].done=true;
    sample["companionDailies"]=json!(cards);
    export_full(
        &src.0,
        &path,
        sample,
        Some(&checklist),
        Some(phrase),
    )
    .unwrap();
    let raw = fs::read(&path).unwrap();
    assert!(raw.starts_with(b"ECCBAK01"));
    assert!(prepare_inner(&path, false, Some("incorrect passphrase")).is_err());
    let mut damaged = raw.clone();
    damaged[40] ^= 1;
    assert!(protected::open(damaged, phrase).is_err());
    assert!(protected::open(raw[..35].to_vec(), phrase).is_err());
    let pending = prepare_inner(&path, false, Some(phrase)).unwrap();
    assert_eq!(pending.media.len(), 3);
    assert_eq!(pending.planner.as_ref(), Some(&checklist));
    let restored=crate::routines::board(&pending.data).unwrap();
    assert_eq!(restored[2].notes,"Retain after restore");
    assert!(restored[2].activities[0].done);
    assert_eq!(fs::read_dir(&dst.0).unwrap().count(), 1);
    let (store, r) = start(&dst.0);
    install(&store, &r.data, &Planner::default(), &pending).unwrap();
    assert_eq!(Planner::load(&dst.0.join(PLAN)).unwrap(), checklist);
}
#[test]
fn password_prompt_cancel_and_mismatch() {
    let mut a = App::default();
    a.page = 13;
    a.setup = None;
    a.store.native = true;
    a.store.blocked = false;
    use Action::*;
    let secret = Secret("a very long passphrase".to_string().into());
    assert!(!format!("{secret:?}").contains("passphrase"));
    for m in [Protect, Enter(false, secret), Submit] {
        let _ = a.backup_update(m);
    }
    assert!(a.backups.status.contains("match"));
    assert!(!a.backups.busy);
    let _ = a.backup_update(Cancel);
    assert!(a.backups.prompt.is_none() && a.backups.password.0.is_empty());
}
#[test]
fn rejected_imports_preserve_workspace_and_recovery() {
    let t = Temp::new();
    let root = &t.0;
    let _ = start(root);
    let original = collect(root, sample(root), Some(&Planner::default())).unwrap();
    let path = root.join("invalid.zip");
    let before = fs::read(root.join(WORK)).unwrap();
    fs::write(root.join(UNDO), b"prior recovery").unwrap();
    for (name, bytes) in [
        ("manifest.json", b"{".to_vec()),
        ("manifest.json", vec![0; limit("manifest.json") + 1]),
        (WORK, b"{}".to_vec()),
        ("Manifest.json", vec![]),
    ] {
        let mut files = original.clone();
        files.insert(name.into(), bytes);
        write_zip(File::create(&path).unwrap(), files).unwrap();
        assert!(!prepare(&path, false).unwrap_err().is_empty());
    }
    let mut z = ZipWriter::new(File::create(&path).unwrap());
    z.add_symlink(WORK, "manifest.json", SimpleFileOptions::default())
        .unwrap();
    drop(z.finish().unwrap());
    assert!(prepare(&path, false).is_err());
    assert_eq!(fs::read(root.join(WORK)).unwrap(), before);
    assert_eq!(fs::read(root.join(UNDO)).unwrap(), b"prior recovery");
    assert_eq!(
        fs::read(root.join("notes-v1/files/att_1.log")).unwrap(),
        b"guide"
    );
    assert!(!root.join(PENDING).exists());
}

fn shared_sample(root: &Path) -> Value {
    let mut data = sample(root);
    for (group, base, _) in SOURCES {
        let dir = root.join(base).join("files");
        fs::copy(dir.join("att_1.log"), dir.join("att_2.log")).unwrap();
        let list = data[group][0]["attachments"].as_array_mut().unwrap();
        let mut second = list[0].clone();
        second["id"] = json!("att_2");
        second["caption"] = json!("Separate caption");
        second["name"] = json!("second.log");
        list.push(second);
    }
    data
}

// Reproduce the Beta 9 transport metadata with valid manifest hashes.
fn old_shared_archive(root: &Path, data: Value) -> Vec<u8> {
    let mut files = collect(root, data, Some(&Planner::default())).unwrap();
    let mut old = checked(&files.remove(WORK).unwrap()).unwrap();
    for (group, _, _) in SOURCES {
        let list = old[group][0]["attachments"].as_array_mut().unwrap();
        let old_id = list[0]["id"].clone();
        list[1].as_object_mut().unwrap().remove("nativeBlob");
        list[1]["id"] = old_id;
    }
    let bytes = encode(&old).unwrap();
    assert!(checked(&bytes).is_err());
    files.insert(WORK.into(), bytes);
    files.remove("manifest.json");
    let sums: BTreeMap<_, _> = files.iter().map(|(name, b)| (name, hash(b))).collect();
    files.insert(
        "manifest.json".into(),
        encode(&json!({"format":"eso-native-1","sha256":sums})).unwrap(),
    );
    let mut buf = std::io::Cursor::new(Vec::new());
    write_zip(&mut buf, files).unwrap();
    buf.into_inner()
}

fn check_shared_round_trip(password: Option<&str>) {
    let src = Temp::new();
    let dst = Temp::new();
    let data = shared_sample(&src.0);
    let old_zip = old_shared_archive(&src.0, data.clone());
    let old = dst.0.join(if password.is_some() {
        "received.bin"
    } else {
        "old.zip"
    });
    if let Some(pass) = password {
        protected::write(File::create(&old).unwrap(), pass, old_zip).unwrap();
    } else {
        fs::write(&old, old_zip).unwrap();
    }
    assert_eq!(needs_password(&old).unwrap(), password.is_some());
    let original = fs::read(&old).unwrap();
    let recovered = prepare_inner(&old, false, password).unwrap();
    assert_eq!(fs::read(&old).unwrap(), original);
    let new_file = dst.0.join("new.zip");
    export_full(&src.0, &new_file, data, Some(&Planner::default()), password).unwrap();
    drop(src);
    let fresh = prepare_inner(&new_file, false, password).unwrap();
    assert_eq!(fresh.media.len(), 3);
    assert_eq!(fresh.data, recovered.data);
    let (store, r) = start(&dst.0);
    install(&store, &r.data, &Planner::default(), &recovered).unwrap();
    let mut restored = checked(&fs::read(store.path).unwrap()).unwrap();
    for (group, base, _) in SOURCES {
        let list = restored[group][0]["attachments"].as_array_mut().unwrap();
        assert_eq!(list.len(), 2);
        assert_ne!(list[0]["id"], list[1]["id"]);
        assert_eq!(list[0]["name"], "Test.LOG");
        assert_eq!(list[0]["caption"], "Keep");
        assert_eq!(list[1]["name"], "second.log");
        assert_eq!(list[1]["caption"], "Separate caption");
        let path =
            |item: &Value| files::attachment_path(&dst.0.join(base), item, None, "").unwrap();
        assert_eq!(path(&list[0]), path(&list[1]));
        list.remove(0);
        assert!(path(&list[0]).is_file());
    }
    let again = dst.0.join("again.zip");
    export(&dst.0, &again, restored, Some(&Planner::default())).unwrap();
    let reopened = prepare(&again, false).unwrap();
    for (group, _, _) in SOURCES {
        let list = reopened.data[group][0]["attachments"].as_array().unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0]["caption"], "Separate caption");
    }
}

#[test]
fn duplicate_attachment_zip_round_trip() {
    check_shared_round_trip(None)
}

#[test]
fn duplicate_attachment_protected_round_trip() {
    check_shared_round_trip(Some("local synthetic backup"))
}

fn years_of_use(days: i64, tasks: usize) {
    let src = Temp::new();
    let dst = Temp::new();
    let now = "2022-01-01T16:00:00Z".parse::<chrono::DateTime<chrono::Utc>>().unwrap();
    let mut v = shared_sample(&src.0);
    v["settings"] = json!({"timeZone":"America/New_York","autoReset":true,"nativeTaskCharacter":"hero"});
    v["characters"] = json!([{"id":"hero","name":"Fictional Hero","activeBuildId":"build"}]);
    v["playerBuilds"] = json!([{"id":"build","characterId":"hero","name":"Trial build"}]);
    v["playerTests"][0]["playerBuildId"] = json!("build");
    v["startingBalances"] = json!({"carried":100,"bank":250});
    v["items"] = json!([{"type":"daily","id":"daily","completed":true},{"type":"weekly","id":"weekly","completed":true}]);
    v = crate::cycles::advance(&v, now, true).unwrap().unwrap().0;
    let mut weeks = 0;
    for day in 1..=days {
        v["items"][0]["completed"] = json!(true);
        let (next, reset) = crate::cycles::advance(&v, now + chrono::Duration::days(day), false)
            .unwrap().unwrap();
        assert!(reset[0] && next["items"][0]["completed"] == false);
        weeks += i64::from(reset[1]);
        v = next;
    }
    assert!((weeks - days / 7).abs() <= 1);
    for i in 2..tasks {
        v["items"].as_array_mut().unwrap().push(json!({"id":format!("goal_{i}"),"type":"goal","title":"Synthetic goal","characterId":"hero"}));
    }
    v["transactions"] = Value::Array((0..days).map(|i|json!({"id":format!("t{i}"),"kind":"income","account":"carried","amount":10,"date":(now+chrono::Duration::days(i)).to_rfc3339()})).collect());
    let (mut src_store, mut saved) = start(&src.0);
    src_store.commit(&mut saved, v.clone()).unwrap();
    let reopened = checked(&fs::read(src_store.path).unwrap()).unwrap();
    assert_eq!(v, reopened);
    let zip = dst.0.join("original.zip");
    fs::write(&zip, old_shared_archive(&src.0, reopened.clone())).unwrap();
    let legacy = prepare(&zip, false).unwrap();
    let path = dst.0.join("years.eccbackup");
    let pass = Some("synthetic profile only");
    export_full(&src.0, &path, reopened, Some(&Planner::default()), pass).unwrap();
    let (store, old) = start(&dst.0);
    let before = fs::read(&store.path).unwrap();
    assert!(prepare_inner(&path, false, Some("wrong")).is_err());
    assert_eq!(fs::read(&store.path).unwrap(), before);
    let prepared = prepare_inner(&path, false, pass).unwrap();
    assert_eq!(prepared.data, legacy.data);
    install(&store, &old.data, &Planner::default(), &prepared).unwrap();
    let restored = checked(&fs::read(&store.path).unwrap()).unwrap();
    for field in ["characters", "playerBuilds", "transactions", "items"] {
        assert_eq!(restored[field], v[field])
    }
    assert_eq!(restored["settings"]["nativeTaskCharacter"], "hero");
    assert_eq!(restored["playerTests"][0]["playerBuildId"], "build");
    assert_eq!(crate::economy::balances(&restored).total(), Some(350 + 10 * i128::from(days)));
    for (group, base, _) in SOURCES {
        for item in restored[group][0]["attachments"].as_array().unwrap() {
            let p = files::attachment_path(&dst.0.join(base), item, None, "").unwrap();
            assert_eq!(fs::read(p).unwrap(), if group == "notes" { &b"guide"[..] } else { &b"damage"[..] });
        }
    }
}
#[test]
fn multi_year_recovery() {
    years_of_use(3 * 365, 120)
}
#[test]
fn decade_at_task_limit() {
    years_of_use(3653, 5000)
}

#[test]
fn import_preserves_device_password_settings() {
    let root = Temp::new();
    let (store, old) = start(&root.0);
    let local = root.0.join(crate::privacy::FILE);
    fs::write(&local, b"device-only sentinel").unwrap();
    let archive = collect(&root.0, sample(&root.0), Some(&Planner::default())).unwrap();
    assert!(!archive.contains_key(crate::privacy::FILE));
    assert!(!archive.values().any(|s| s.windows(20).any(|b| b == b"device-only sentinel")));
    let source = root.0.join("import.json");
    fs::write(&source, encode(&crate::setup::fresh()).unwrap()).unwrap();
    let incoming = prepare(&source, false).unwrap();
    install(&store, &old.data, &Planner::default(), &incoming).unwrap();
    assert_eq!(fs::read(local).unwrap(), b"device-only sentinel");
}

#[test]
fn rc_retained_media_round_trip_and_missing_file(){
    let src=Temp::new();
    let dst=Temp::new();
    let mut d=sample(&src.0);
    for key in ["notes","playerTests","companionTests"]{
        let row=d[key].as_array_mut().unwrap().remove(0);
        crate::recovery::keep(&mut d,key,0,row).unwrap();
    }
    let path=dst.0.join("retained.zip");
    export(&src.0,&path,d.clone(),Some(&Planner::default())).unwrap();
    let plan=prepare(&path,false).unwrap();
    let (store,old)=start(&dst.0);
    install(&store,&old.data,&Planner::default(),&plan).unwrap();
    for item in crate::companions::rows(&plan.data,crate::recovery::BIN){
        verify_retained(&dst.0,item).unwrap();
    }
    fs::remove_file(src.0.join("notes-v1/images/i123.png")).unwrap();
    assert!(verify_retained(&src.0,&d[crate::recovery::BIN][2]).is_err());
}
