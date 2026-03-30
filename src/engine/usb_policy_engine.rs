pub struct USBPolicyEngine {
    allowed_serials: Vec<String>,
}

impl USBPolicyEngine {
    pub fn evaluate_usb(&self, vid: &str, pid: &str, serial: &str, device_class: &str) {
        todo!("evaluate usb");
        if device_class == "HID_KEYBOARD" {}
    }

    fn disable_device(&self, vid: &str, pid: &str) {
        todo!();
    }

    fn mount_readonly(&self) {
        todo!();
    }
}
