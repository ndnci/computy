use crate::domain::{Check, Status};
use serde_json::{Value, json};

pub fn parse_smart(value: &Value) -> Check {
    let mut result = Check::new("smart", Status::Unavailable, "SMART status unavailable.");
    result.component = "storage".into();
    result.name = "SMART / NVMe telemetry".into();
    result.limitations = vec![
        "SMART is an indicator reported by the disk, not a guarantee against future failure."
            .into(),
        "USB adapters and RAID controllers can hide the telemetry.".into(),
    ];
    let exit = value
        .pointer("/smartctl/exit_status")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    result.metrics = json!({"smartctl_exit_status":exit,"model":value.get("model_name"),
        "temperature_c":value.pointer("/temperature/current"),"power_on_hours":value.pointer("/power_on_time/hours"),
        "nvme":value.get("nvme_smart_health_information_log"),"ata_attributes":value.pointer("/ata_smart_attributes/table"),
        "self_test_log":value.get("ata_smart_self_test_log"),"nvme_self_test_log":value.get("nvme_self_test_log")});
    let health = value
        .pointer("/smart_status/passed")
        .and_then(Value::as_bool);
    let nvme = value.get("nvme_smart_health_information_log");
    let critical = nvme
        .and_then(|n| n.get("critical_warning"))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let errors = nvme
        .and_then(|n| n.get("media_errors"))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let wear = nvme
        .and_then(|n| n.get("percentage_used"))
        .and_then(Value::as_u64);
    let attributes = value
        .pointer("/ata_smart_attributes/table")
        .and_then(Value::as_array);
    let pending = attributes
        .map(|attrs| {
            attrs
                .iter()
                .filter(|a| [197, 198].contains(&a["id"].as_u64().unwrap_or(0)))
                .filter_map(|a| a.pointer("/raw/value").and_then(Value::as_u64))
                .sum::<u64>()
        })
        .unwrap_or(0);
    let reallocated = attributes
        .and_then(|a| a.iter().find(|a| a["id"] == 5))
        .and_then(|a| a.pointer("/raw/value"))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    if health == Some(false) || critical != 0 || errors > 0 || pending > 0 || exit & 0b00011000 != 0
    {
        result.status = Status::Failed;
        result.message =
            "The disk reports a problem: back up your data and review the report.".into();
    } else if exit & 7 != 0 {
        result.message =
            "SMART reading refused or incomplete; check the tool and the access permissions."
                .into();
    } else if exit & 0b11100000 != 0 || wear.is_some_and(|w| w >= 100) || reallocated > 0 {
        result.status = Status::Warning;
        result.message =
            "SMART reports wear or a history of errors that needs a closer look.".into();
    } else if health == Some(true)
        || nvme.is_some_and(|n| n.get("critical_warning").and_then(Value::as_u64) == Some(0))
    {
        result.status = Status::Passed;
        result.message = "No warning in the available SMART indicators.".into();
    }
    if exit & 7 != 0 {
        result
            .limitations
            .push("Some SMART commands failed; the telemetry data is incomplete.".into());
    }
    result
}
