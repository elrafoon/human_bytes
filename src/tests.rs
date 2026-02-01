#[cfg(not(feature = "si-units"))]
mod decimal {
    use crate::{from_human_bytes, to_human_bytes};

    #[test]
    fn no_unit() {
        assert!(matches!(from_human_bytes("1500"), Ok(1500.0)));
    }

    #[test]
    fn nothing() {
        assert_eq!(to_human_bytes(0_u32), "0 B".to_string());
        assert_eq!(from_human_bytes("0B").unwrap(), 0.0);
        assert_eq!(from_human_bytes("0 B").unwrap(), 0.0);
    }

    #[test]
    fn bytes() {
        assert_eq!(to_human_bytes(550_u32), "550 B".to_string());
        assert_eq!(from_human_bytes("550B").unwrap(), 550.0);
        assert_eq!(from_human_bytes("550 B").unwrap(), 550.0);
    }
    #[test]
    fn kilobytes() {
        assert_eq!(to_human_bytes(550_000_u32), "550 KB".to_string());
        assert_eq!(from_human_bytes("550KB").unwrap(), 550_000.0);
        assert_eq!(from_human_bytes("550 KB").unwrap(), 550_000.0);
    }

    #[test]
    fn megabytes() {
        assert_eq!(to_human_bytes(650_000_000_u32), "650 MB".to_string());
        assert_eq!(from_human_bytes("650MB").unwrap(), 650_000_000.0);
        assert_eq!(from_human_bytes("650 MB").unwrap(), 650_000_000.0);
    }

    #[test]
    fn gigabytes() {
        assert_eq!(
            to_human_bytes(15_300_000_000_u64 as f64),
            "15.3 GB".to_string()
        );
        assert_eq!(from_human_bytes("15.3GB").unwrap(), 15_300_000_000.0);
        assert_eq!(from_human_bytes("15.3 GB").unwrap(), 15_300_000_000.0);
    }

    #[test]
    fn terabytes() {
        assert_eq!(to_human_bytes(2_500_000_000_000_u64 as f64), "2.5 TB");
        assert_eq!(from_human_bytes("2.5TB").unwrap(), 2_500_000_000_000.0);
        assert_eq!(from_human_bytes("2.5 TB").unwrap(), 2_500_000_000_000.0);
    }
}

#[cfg(feature = "si-units")]
mod binary {
    use crate::{from_human_bytes, to_human_bytes};

    #[test]
    fn no_unit() {
        assert!(matches!(from_human_bytes("1500"), Ok(1500.0)));
    }

    #[test]
    fn nothing() {
        assert_eq!(to_human_bytes(0_u32), "0 B".to_string());
        assert_eq!(from_human_bytes("0B").unwrap(), 0.0);
        assert_eq!(from_human_bytes("0 B").unwrap(), 0.0);
    }

    #[test]
    fn bytes() {
        assert_eq!(to_human_bytes(550_u32), "550 B".to_string());
        assert_eq!(from_human_bytes("550B").unwrap(), 550.0);
        assert_eq!(from_human_bytes("550 B").unwrap(), 550.0);
    }
    #[test]
    fn kibibytes() {
        assert_eq!(to_human_bytes(563_200_u32), "550 KiB".to_string());
        assert_eq!(from_human_bytes("550KiB").unwrap(), 563_200.0);
        assert_eq!(from_human_bytes("550 KiB").unwrap(), 563_200.0);
    }

    #[test]
    fn mebibytes() {
        assert_eq!(to_human_bytes(681_574_400_u32), "650 MiB".to_string());
        assert_eq!(from_human_bytes("650MiB").unwrap(), 681_574_400.0);
        assert_eq!(from_human_bytes("650 MiB").unwrap(), 681_574_400.0);
    }

    #[test]
    fn gibibytes() {
        assert_eq!(
            to_human_bytes(16_428_249_907_u64 as f64),
            "15.3 GiB".to_string()
        );
        assert_eq!(from_human_bytes("15.3GiB").unwrap(), 16_428_249_907.2);
        assert_eq!(from_human_bytes("15.3 GiB").unwrap(), 16_428_249_907.2);
    }

    #[test]
    fn tebibytes() {
        // Hacky, I know, but easier to write ;)
        let tebibyte: u64 = 2_u64.pow(40);
        assert_eq!(
            to_human_bytes(((tebibyte * 2) + (tebibyte / 2)) as f64),
            "2.5 TiB"
        );
        assert_eq!(from_human_bytes("2.5TiB").unwrap(), 2.5 * (tebibyte as f64));
        assert_eq!(
            from_human_bytes("2.5 TiB").unwrap(),
            2.5 * (tebibyte as f64)
        );
    }
}
