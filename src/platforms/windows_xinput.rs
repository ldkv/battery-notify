//! Battery level of Xbox controllers through XInput, e.g. connected with the Xbox Wireless Adapter, which has no
//! HID interface. XInput only reports four steps: empty, low, medium, full.

const BATTERY_TYPE_DISCONNECTED: u8 = 0;
const BATTERY_TYPE_WIRED: u8 = 1;
/// Percent shown for the empty, low, medium and full steps: empty is below the default critical threshold, low
/// below the default low threshold.
const STEP_LEVELS: [u8; 4] = [5, 20, 60, 100];
const NAME: &str = "Xbox controller";

/// Name and level of the controllers on battery, given the battery type and level of each XInput slot in order.
/// None for the controllers of the Bluetooth list: Windows already reports a precise level for them, and XInput
/// can't tell which slots they are in.
pub fn controller_batteries(slots: &[(u8, u8)], bluetooth_names: &[String]) -> Vec<(String, u8)> {
    if bluetooth_names.iter().any(|name| name.to_lowercase().contains("xbox")) {
        return Vec::new();
    }
    slots
        .iter()
        .filter(|(battery_type, _)| ![BATTERY_TYPE_DISCONNECTED, BATTERY_TYPE_WIRED].contains(battery_type))
        .enumerate()
        .map(|(index, (_, step))| {
            let name = if index == 0 { NAME.to_string() } else { format!("{NAME} {}", index + 1) };
            (name, STEP_LEVELS[usize::from(*step).min(STEP_LEVELS.len() - 1)])
        })
        .collect()
}

/// Battery type and level of each of the 4 XInput slots, BATTERY_TYPE_DISCONNECTED for the empty ones.
#[cfg(windows)]
#[allow(unsafe_code)]
pub fn read_slots() -> Vec<(u8, u8)> {
    use windows::Win32::Foundation::ERROR_SUCCESS;
    use windows::Win32::UI::Input::XboxController::{
        BATTERY_DEVTYPE_GAMEPAD, XINPUT_BATTERY_INFORMATION, XINPUT_STATE, XInputGetBatteryInformation, XInputGetState,
        XUSER_MAX_COUNT,
    };

    (0..XUSER_MAX_COUNT)
        .map(|user| {
            let mut state = XINPUT_STATE::default();
            // SAFETY: valid pointers to structures of the expected types, user index within XUSER_MAX_COUNT
            if unsafe { XInputGetState(user, std::ptr::from_mut(&mut state)) } != ERROR_SUCCESS.0 {
                return (BATTERY_TYPE_DISCONNECTED, 0);
            }
            let mut battery = XINPUT_BATTERY_INFORMATION::default();
            // SAFETY: as above
            if unsafe { XInputGetBatteryInformation(user, BATTERY_DEVTYPE_GAMEPAD, std::ptr::from_mut(&mut battery)) }
                != ERROR_SUCCESS.0
            {
                return (BATTERY_TYPE_DISCONNECTED, 0);
            }
            (battery.BatteryType.0, battery.BatteryLevel.0)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const NIMH: u8 = 3;
    const ALKALINE: u8 = 2;

    #[test]
    fn controllers_on_battery_are_named_in_slot_order() {
        let slots = [(BATTERY_TYPE_DISCONNECTED, 0), (NIMH, 1), (BATTERY_TYPE_WIRED, 3), (ALKALINE, 3), (0xFF, 0)];
        assert_eq!(
            controller_batteries(&slots, &[]),
            [
                ("Xbox controller".to_string(), 20),
                ("Xbox controller 2".to_string(), 100),
                ("Xbox controller 3".to_string(), 5)
            ]
        );
    }

    #[test]
    fn bluetooth_xbox_controllers_are_left_to_the_bluetooth_list() {
        let slots = [(NIMH, 2)];
        assert_eq!(controller_batteries(&slots, &["Headphones".to_string()]), [("Xbox controller".to_string(), 60)]);
        assert_eq!(controller_batteries(&slots, &["Xbox Wireless Controller".to_string()]), []);
    }
}
