//! JSON written while dates were `chrono::DateTime<Utc>` must stay readable.

use konnektoren_core::challenges::PerformanceRecord;
use konnektoren_core::challenges::custom::CustomChallengeState;
use konnektoren_core::marketplace::Coupon;

const DATES: [(&str, i128); 6] = [
    ("2026-01-01T00:00:00Z", 1_767_225_600_000_000_000),
    ("2026-01-01T00:00:00.100Z", 1_767_225_600_100_000_000),
    ("2026-01-01T00:00:00.123456Z", 1_767_225_600_123_456_000),
    ("2026-01-01T00:00:00.123456789Z", 1_767_225_600_123_456_789),
    ("2026-01-01T00:00:00+00:00", 1_767_225_600_000_000_000),
    ("2026-01-01T02:00:00+02:00", 1_767_225_600_000_000_000),
];

#[test]
fn performance_records_are_readable() {
    for (date, nanos) in DATES {
        let json = format!(
            r#"{{"game_path_id":"g","profile_name":"p","challenges_performance":[["c",100,5]],
            "total_challenges":1,"performance_percentage":100,"date":"{date}"}}"#
        );
        let record: PerformanceRecord = serde_json::from_str(&json).unwrap();
        assert_eq!(record.date.as_nanosecond(), nanos, "{date}");
        let json = serde_json::to_string(&record).unwrap();
        assert_eq!(
            serde_json::from_str::<PerformanceRecord>(&json).unwrap(),
            record
        );
    }
}

#[test]
fn coupons_are_readable() {
    for (date, nanos) in DATES {
        let json = format!(
            r#"{{"id":"00000000-0000-0000-0000-000000000000","code":"X","challenge_ids":["c"],
            "max_uses":1,"uses_remaining":1,"expiration_date":"{date}","used_by":[]}}"#
        );
        let coupon: Coupon = serde_json::from_str(&json).unwrap();
        assert_eq!(coupon.expiration_date.as_nanosecond(), nanos, "{date}");
    }
}

#[test]
fn dates_are_written_as_rfc_3339_in_utc() {
    let state = CustomChallengeState {
        start_time: Some("2026-01-01T02:00:00+02:00".parse().unwrap()),
        ..Default::default()
    };
    let json = serde_json::to_value(&state).unwrap();
    assert_eq!(json["start_time"], "2026-01-01T00:00:00Z");
    assert_eq!(json["end_time"], serde_json::Value::Null);
}
