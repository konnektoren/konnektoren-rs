//! Certificates issued while `date` was a `chrono::DateTime<Utc>` must stay valid.
#![cfg(feature = "certificates")]

use konnektoren_core::certificates::CertificateData;

/// Dates with 0, 3, 6 and 9 fractional digits, with and without trailing zeros.
const ISSUED_WITH_CHRONO: [&str; 8] = [
    "l6hMZXZlbCBBMQwKU6ZQbGF5ZXK0MjAyNi0wMS0wMVQwMDowMDowMFrcAEDMlMykzOB0zLN6E2fM3GYrzLnM9zPM2szsdF1cT8z5zPDMmszhYHTMowhAzPkuzKwYegLMzw3Mk8zbzLLM5MzjecynGcy5zK86cgHMkhFcLcyezJXMmczkc2bMucyyzPcB",
    "l6hMZXZlbCBBMQwKU6ZQbGF5ZXK4MjAyNi0wMS0wMVQwMDowMDowMC4xMDBa3ABAzL_MxG_Myn05VXHMzBNrzLTMlBzMj8zuzLIZTWlYzL3Mz8zyejbM1H7Mhwx8zJbM5XttPRs2cyAKPMzBzInMgAXMvszDzKfMk3rMnQJbzOQAK8y0UR3M4lXM8QE",
    "l6hMZXZlbCBBMQwKU6ZQbGF5ZXK4MjAyNi0wMS0wMVQwMDowMDowMC4xMjBa3ABAzM7M7EoIzOvMgMy9FcykXVd1B0TM7cytzKPMgczqB1HM9EICzIvM43XMiWtfcicHEQzM-8yzKTPM4zNWSCx-zN9-dlYGQ8z6Jic7zL0nAMz5zIzMkcyeHA0",
    "l6hMZXZlbCBBMQwKU6ZQbGF5ZXK4MjAyNi0wMS0wMVQwMDowMDowMC4xMjNa3ABAdQlszPvMt8zxYczbzKFoE8zbFMzPPClxzKFoWh4xzLRpRMyqzP4xSC9CMFvMiT58zNYwzOwvEHsaCczSDhXM9MyQzKvMwzctcsyLzLHMrczpccyOzJDMgszTDA",
    "l6hMZXZlbCBBMQwKU6ZQbGF5ZXK7MjAyNi0wMS0wMVQwMDowMDowMC4xMjM0NTBa3ABAzLHMlxrMyV_M3RTMzMypzNoWYQROzNPMzHDMinBYzJnMm8zpzNETZUwHzIbM7cy6zOzM6szARg3Ml2_MusyQKsziHszXzOlozIwrzI_MhEImZyfMncyPIG8vzJrM-Mz3TQE",
    "l6hMZXZlbCBBMQwKU6ZQbGF5ZXK7MjAyNi0wMS0wMVQwMDowMDowMC4xMjM0NTZa3ABAzMM1zMzMoA9FzOXMyH3My8z2zPvMmWtLzIDM-czSNyfM72bM98zeB8yczKlicTzMrMz4EsyezLRiQGgqzKl4zIbMyMzKzIxLzJxtP8y3zKDMwMyxVsyBzOTM738qzLYcXsyiCg",
    "l6hMZXZlbCBBMQwKU6ZQbGF5ZXK-MjAyNi0wMS0wMVQwMDowMDowMC4xMjM0NTY3MDBa3ABAfMzfzKXM5BjMnsygPToVcczJzOhWzM7M1ypHzOXM4DEjCmvMhMzWzIDM7kUEzLYjA8zFzMRbYj3M7B0-zLLM7sy2zK7MnDZUzOkwdyJGzKleQRdMV8z9zO3MwDAK",
    "l6hMZXZlbCBBMQwKU6ZQbGF5ZXK-MjAyNi0wMS0wMVQwMDowMDowMC4xMjM0NTY3ODla3ABAzOMeBMzWzLLMv35kzLM5zM9RzJ9azIjM-cznzOnMiWbM-CPMpczBzJI5c0JKzMHMlMyyJyHMhRvM9czbVjbMi3Y3zLp-QibM1cyMDcyEBczNHcy3zJ3Mq8zgT8zYzPvMv8yxCw",
];

#[test]
fn issued_certificates_are_reproduced_byte_for_byte() {
    for issued in ISSUED_WITH_CHRONO {
        let certificate = CertificateData::from_base64(issued).unwrap();
        assert_eq!(certificate.to_base64().unwrap(), issued);
    }
}

#[test]
fn issued_certificates_still_verify() {
    // The certificates above are signed with the key of builds without a configured key.
    if option_env!("SIGNATURE_PRIVATE_KEY").is_some() {
        return;
    }
    for issued in ISSUED_WITH_CHRONO {
        let certificate = CertificateData::from_base64(issued).unwrap();
        assert!(certificate.verify().unwrap(), "{}", certificate.date);
    }
}

#[test]
fn certificate_hash_is_uppercase_hex() {
    let certificate = CertificateData::from_base64(ISSUED_WITH_CHRONO[0]).unwrap();
    assert_eq!(
        certificate.to_sha256().unwrap(),
        b"FD7A9981268381219CE13B835BE1C1221C5FE2A06DA18CE61406D1AD11D82E40"
    );
}
