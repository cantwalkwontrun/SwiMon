//! Offline solar position, using UTC so neither DST nor a local date rollover
//! requires special handling. https://gml.noaa.gov/grad/solcalc/solareqns.PDF
use crate::model::RiverLocation;
use windows_sys::Win32::{
    Foundation::SYSTEMTIME,
    System::{
        SystemInformation::{GetLocalTime, GetSystemTime},
        Time::{
            DYNAMIC_TIME_ZONE_INFORMATION, GetDynamicTimeZoneInformation, TIME_ZONE_ID_INVALID,
        },
    },
};
mod zones;

fn reference(key: &str) -> Option<(&'static str, RiverLocation)> {
    zones::ZONES
        .iter()
        .find(|row| row.0.eq_ignore_ascii_case(key))
        .map(|&(_, city, latitude, longitude)| {
            (
                city,
                RiverLocation {
                    latitude,
                    longitude,
                },
            )
        })
}

fn windows_reference() -> Option<(&'static str, RiverLocation)> {
    let mut zone = DYNAMIC_TIME_ZONE_INFORMATION::default();
    // SAFETY: the API writes into this valid, owned structure.
    if unsafe { GetDynamicTimeZoneInformation(&mut zone) } == TIME_ZONE_ID_INVALID {
        return None;
    }
    let key = zone.TimeZoneKeyName.split(|&unit| unit == 0).next()?;
    reference(&String::from_utf16_lossy(key))
}

fn clock_night(hour: u16) -> bool {
    !(6..18).contains(&hour)
}

#[derive(Default)]
pub(super) struct Sun {
    last: Option<(Option<RiverLocation>, [u16; 5], bool)>,
    pub(super) zone: Option<(&'static str, RiverLocation)>,
}

impl Sun {
    pub(super) fn night(&mut self, location: Option<RiverLocation>) -> bool {
        let mut utc = SYSTEMTIME::default();
        // SAFETY: GetSystemTime writes a complete UTC time to this valid buffer.
        unsafe { GetSystemTime(&mut utc) };
        let stamp = [utc.wYear, utc.wMonth, utc.wDay, utc.wHour, utc.wMinute];
        if let Some((place, minute, night)) = self.last
            && place == location
            && minute == stamp
        {
            return night;
        }
        // Recheck the system zone once a minute while visible, including
        // after a move. Never save the derived city in the user's profile.
        self.zone = windows_reference();
        let night = if let Some(place) = location.or(self.zone.map(|(_, place)| place)) {
            is_night(place, stamp)
        } else {
            let mut local = SYSTEMTIME::default();
            // SAFETY: GetLocalTime initialises the supplied SYSTEMTIME.
            unsafe { GetLocalTime(&mut local) };
            clock_night(local.wHour)
        };
        self.last = Some((location, stamp, night));
        night
    }
}

fn is_night(location: RiverLocation, [year, month, day, hour, minute]: [u16; 5]) -> bool {
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let before = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334][usize::from(month - 1)];
    let days = before + day - 1 + u16::from(leap && month > 2);
    let minutes = f64::from(hour * 60 + minute);
    let gamma = std::f64::consts::TAU * (f64::from(days) + minutes / 1440. - 0.5)
        / if leap { 366. } else { 365. };
    let (s, c) = gamma.sin_cos();
    let (s2, c2) = (2. * gamma).sin_cos();
    let (s3, c3) = (3. * gamma).sin_cos();
    let correction =
        229.18 * (0.000075 + 0.001868 * c - 0.032077 * s - 0.014615 * c2 - 0.040849 * s2);
    let declination = 0.006918 - 0.399912 * c + 0.070257 * s - 0.006758 * c2 + 0.000907 * s2
        - 0.002697 * c3
        + 0.00148 * s3;
    let angle = ((minutes + correction) / 4. + location.longitude - 180.).to_radians();
    let (lat_s, lat_c) = location.latitude.to_radians().sin_cos();
    // Apparent sunrise includes refraction and the radius of the solar disc.
    // Comparing altitude directly also handles polar day and polar night.
    lat_s * declination.sin() + lat_c * declination.cos() * angle.cos()
        < (-0.833_f64).to_radians().sin()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn london_sunrise_and_sunset_in_utc() {
        let night = |month, hour, minute| {
            is_night(
                reference("GMT Standard Time").unwrap().1,
                [2026, month, 21, hour, minute],
            )
        };
        assert!(night(6, 3, 30));
        assert!(!night(6, 3, 55));
        assert!(!night(6, 20, 10));
        assert!(night(6, 20, 35));
        assert!(night(12, 7, 50));
        assert!(!night(12, 8, 20));
        assert!(!night(12, 15, 40));
        assert!(night(12, 16, 10));
    }

    #[test]
    fn auto_location_tracks_the_local_sun_and_unknown_zones_use_local_hours() {
        let at = [2026, 3, 21, 12, 0];
        let night = |zone| is_night(reference(zone).unwrap().1, at);
        assert!(night("Pacific Standard Time"));
        assert!(!night("GMT Standard Time"));
        assert!(night("AUS Eastern Standard Time"));
        assert_eq!(reference("Nepal Standard Time").unwrap().1.longitude, 85.3);
        assert_eq!(reference("UTC"), None);
        assert_eq!([5, 6, 17, 18].map(clock_night), [true, false, false, true]);
        let mut ids = std::collections::BTreeSet::new();
        for &(key, city, lat, lon) in zones::ZONES {
            assert!(ids.insert(key) && !city.is_empty());
            assert!((-90.0..=90.).contains(&lat) && (-180.0..=180.).contains(&lon));
        }
    }

    #[test]
    fn handles_polar_days_leap_days_and_the_date_line() {
        let pole = RiverLocation {
            latitude: 90.,
            longitude: 0.,
        };
        assert!(!is_night(pole, [2024, 6, 21, 0, 0]));
        assert!(is_night(pole, [2024, 12, 21, 12, 0]));
        for longitude in [-180., 180.] {
            let place = RiverLocation {
                latitude: 0.,
                longitude,
            };
            assert!(!is_night(place, [2024, 2, 29, 0, 0]));
            assert!(is_night(place, [2024, 3, 1, 12, 0]));
        }
    }
}
