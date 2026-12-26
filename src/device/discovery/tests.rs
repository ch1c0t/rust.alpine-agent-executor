use super::discover_port;
use std::fs;
use std::os::unix::fs::symlink;

#[test]
fn finds_port_by_name_not_device_number() {
    let root = std::env::temp_dir().join("virtio-discovery-one");
    let sysfs = root.join("sysfs");
    let dev = root.join("dev");
    fs::create_dir_all(sysfs.join("vport7p1")).unwrap();
    fs::create_dir_all(&dev).unwrap();
    fs::write(
        sysfs.join("vport7p1/name"), "org.alpine.agent.exec.0\n",
    ).unwrap();
    symlink("/dev/null", dev.join("vport7p1")).unwrap();
    let found = discover_port(&sysfs, &dev, "org.alpine.agent.exec.0")
        .unwrap().unwrap();
    assert_eq!(found.class_entry, "vport7p1");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn ignores_regular_files() {
    let root = std::env::temp_dir().join("virtio-discovery-two");
    let sysfs = root.join("sysfs/vport2p1");
    let dev = root.join("dev");
    fs::create_dir_all(&sysfs).unwrap();
    fs::create_dir_all(&dev).unwrap();
    fs::write(sysfs.join("name"), "expected\n").unwrap();
    fs::write(dev.join("vport2p1"), "not a device").unwrap();
    assert!(discover_port(&root.join("sysfs"), &dev, "expected")
        .unwrap().is_none());
    fs::remove_dir_all(root).unwrap();
}
