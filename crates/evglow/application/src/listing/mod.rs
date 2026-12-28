use crate::port::device_hub::DeviceHub;
use crate::port::device_hub::record::DeviceRecord;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DeviceListing {
    device_records: Vec<DeviceRecord>,
}

impl Layer for DeviceListing {
    type Layer = ApplicationLayer;
}

impl DeviceListing {
    const RULE_WIDTH: usize = 85;
    const ABSENT_NAME: &'static str = "<unknown>";
    const ABSENT_PATH: &'static str = "(none)";

    fn compose_line(device_record: &DeviceRecord) -> String {
        let device_path = device_record.device_path();
        let name = device_record.maybe_name().unwrap_or(Self::ABSENT_NAME);
        let physical_path = device_record
            .maybe_physical_path()
            .unwrap_or(Self::ABSENT_PATH);
        let hint = if device_record.is_keyboard() {
            "  ← keyboard"
        } else {
            ""
        };
        format!("{device_path:<28} {name:<40} {physical_path}{hint}")
    }
}

impl<DeviceHubType: DeviceHub> From<&DeviceHubType> for DeviceListing {
    fn from(device_hub: &DeviceHubType) -> Self {
        let device_records = device_hub.read_devices().collect();
        Self { device_records }
    }
}

impl fmt::Display for DeviceListing {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let title = format!("{:<28} {:<40} PHYSICAL PATH", "PATH", "NAME");
        let rule = "-".repeat(Self::RULE_WIDTH);
        let lines = self.device_records.iter().map(Self::compose_line);
        let text = [title, rule].into_iter().chain(lines).collect::<Vec<_>>();
        write!(formatter, "{}", text.join("\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::port::device_hub::record::tests::fixture::record_factory;
    use crate::port::device_hub::tests::fixture::DeviceHub;

    #[test]
    fn a_listing_is_a_table_that_marks_every_keyboard() {
        let device_record = record_factory("/dev/input/event3", true);
        let path = String::from("/dev/input/event4");
        let peripheral = DeviceRecord::from((path, false, None, None));
        let device_hub = DeviceHub::from(vec![device_record, peripheral]);

        let listing = DeviceListing::from(&device_hub);

        let text = listing.to_string();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(
            lines[0],
            "PATH                         NAME                                     PHYSICAL PATH"
        );
        assert_eq!(lines[1].len(), DeviceListing::RULE_WIDTH);
        assert_eq!(
            lines[2],
            "/dev/input/event3            Wooting                                  usb/input0  ← keyboard"
        );
        assert_eq!(
            lines[3],
            "/dev/input/event4            <unknown>                                (none)"
        );
    }
}
