use std::sync::mpsc::{self, Receiver, Sender};

use jrmouse_core::device::{HidDevice, Transport};
use jrmouse_core::protocol::Report;

pub enum Request {
    Connect,
    Apply(Vec<Report>),
}

pub struct Reply {
    pub connected: bool,
    pub log: Vec<String>,
    pub applied: Option<bool>,
}

pub fn spawn(ctx: crate::egui::Context) -> (Sender<Request>, Receiver<Reply>) {
    let (requests, queue) = mpsc::channel();
    let (results, replies) = mpsc::channel();
    std::thread::spawn(move || {
        let mut device = None;
        for request in queue {
            let mut log = Vec::new();
            let applied = match request {
                Request::Connect => {
                    device = None;
                    match HidDevice::open_first() {
                        Ok(mut connected) => {
                            let info = connected.info();
                            log.push(format!(
                                "open: {} ({:04x}:{:04x})",
                                info.path, info.vendor_id, info.product_id
                            ));
                            match connected.get_feature() {
                                Ok(report) => log.push(format!("get: {}", report.to_hex())),
                                Err(error) => log.push(format!("get failed: {error}")),
                            }
                            device = Some(connected);
                        }
                        Err(error) => log.push(format!("open failed: {error}")),
                    }
                    None
                }
                Request::Apply(reports) => {
                    let ok = device
                        .as_mut()
                        .is_some_and(|transport| send(transport, &reports, &mut log));
                    if !ok {
                        device = None;
                    }
                    Some(ok)
                }
            };
            if results
                .send(Reply {
                    connected: device.is_some(),
                    log,
                    applied,
                })
                .is_err()
            {
                break;
            }
            ctx.request_repaint();
        }
    });
    (requests, replies)
}

pub(crate) fn send(device: &mut impl Transport, reports: &[Report], log: &mut Vec<String>) -> bool {
    for report in reports {
        match device.set_feature(report) {
            Ok(()) => log.push(format!("set: {}", report.to_hex())),
            Err(error) => {
                log.push(format!("set failed: {} ({error})", report.to_hex()));
                return false;
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::send;
    use jrmouse_core::device::{DeviceError, MockTransport, Result, Transport};
    use jrmouse_core::{protocol::Report, settings::Profile};

    #[test]
    fn apply_keeps_the_profile_report_order() {
        let reports = Profile::default().reports();
        let mut transport = MockTransport::new();
        let mut log = Vec::new();
        assert!(send(&mut transport, &reports, &mut log));
        assert_eq!(transport.log, reports);
        assert_eq!(log.len(), reports.len());
    }

    struct Disconnected(usize);

    impl Transport for Disconnected {
        fn set_feature(&mut self, _: &Report) -> Result<()> {
            self.0 += 1;
            Err(DeviceError::NotFound)
        }

        fn get_feature(&mut self) -> Result<Report> {
            Err(DeviceError::NotFound)
        }

        fn is_connected(&self) -> bool {
            false
        }
    }

    #[test]
    fn apply_stops_at_the_first_disconnection() {
        let reports = Profile::default().reports();
        let mut transport = Disconnected(0);
        let mut log = Vec::new();
        assert!(!send(&mut transport, &reports, &mut log));
        assert_eq!(transport.0, 1);
        assert!(log[0].contains("set failed"));
    }
}
