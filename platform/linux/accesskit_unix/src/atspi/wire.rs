//! The AT-SPI calls used by AccessKit. The model types still implement
//! Serde, but their zvariant 5 signatures cannot be used by zbus 6.
//! Keep that difference at the D-Bus boundary.
use super::OwnedObjectAddress;
use accesskit_atspi_common::{Action, Rect};
use atspi::{
    CoordType, Granularity, InterfaceSet, Layer, RelationType, Role, ScrollType, StateSet,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use zbus::{ObjectPath, Signature, Type, Variant};

#[derive(Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct Wire<T>(pub(crate) T);

macro_rules! wire_types {
    ($($model:ty => $repr:ty),* $(,)?) => {
        $(impl Type for Wire<$model> {
            const SIGNATURE: &'static Signature = <$repr as Type>::SIGNATURE;
        })*
    };
}

wire_types! {
    CoordType => u32,
    Granularity => u32,
    ScrollType => u32,
    Layer => u32,
    RelationType => u32,
    Role => u32,
    StateSet => Vec<u32>,
    InterfaceSet => Vec<String>,
    Rect => (i32, i32, i32, i32),
    Vec<Action> => Vec<(String, String, String)>,
}

#[derive(Serialize, Type)]
pub(crate) struct CacheItem {
    pub object: OwnedObjectAddress,
    pub app: OwnedObjectAddress,
    pub parent: OwnedObjectAddress,
    pub index: i32,
    pub children: i32,
    pub ifaces: Wire<InterfaceSet>,
    pub short_name: String,
    pub role: Wire<Role>,
    pub name: String,
    pub states: Wire<StateSet>,
}

#[derive(Serialize, Type)]
pub(crate) struct EventBody<'a> {
    pub kind: &'a str,
    pub detail1: i32,
    pub detail2: i32,
    pub any_data: Variant<'a>,
    properties: BTreeMap<&'a str, Variant<'a>>,
}

impl Default for EventBody<'_> {
    fn default() -> Self {
        Self {
            kind: "",
            detail1: 0,
            detail2: 0,
            any_data: Variant::U32(0),
            properties: BTreeMap::new(),
        }
    }
}

#[zbus::proxy(
    interface = "org.a11y.Status",
    default_service = "org.a11y.Bus",
    default_path = "/org/a11y/bus"
)]
pub(crate) trait Status {
    #[zbus(property)]
    fn is_enabled(&self) -> zbus::Result<bool>;
}

#[zbus::proxy(
    interface = "org.a11y.Bus",
    default_service = "org.a11y.Bus",
    default_path = "/org/a11y/bus"
)]
pub(crate) trait Bus {
    fn get_address(&self) -> zbus::Result<String>;
}

#[zbus::proxy(
    interface = "org.a11y.atspi.Socket",
    default_service = "org.a11y.atspi.Registry",
    default_path = "/org/a11y/atspi/accessible/root"
)]
pub(crate) trait Socket {
    fn embed(&self, plug: &(&str, ObjectPath<'_>)) -> zbus::Result<OwnedObjectAddress>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use atspi::State;
    use zbus::wire::{LE, serialized::Context, to_bytes};

    #[test]
    fn published_atspi_signatures_match_the_registry_protocol() {
        assert_eq!(OwnedObjectAddress::SIGNATURE, "(so)");
        assert_eq!(CacheItem::SIGNATURE, "((so)(so)(so)iiassusau)");
        assert_eq!(EventBody::SIGNATURE, "(siiva{sv})");
        assert_eq!(Wire::<Vec<Action>>::SIGNATURE, "a(sss)");
        assert_eq!(Wire::<Rect>::SIGNATURE, "(iiii)");
        assert_eq!(Wire::<RelationType>::SIGNATURE, "u");
        assert_eq!(Wire::<Layer>::SIGNATURE, "u");
    }

    #[test]
    fn enums_and_both_state_words_round_trip() {
        let context = Context::new(LE, 0);
        let bytes = to_bytes(context, &1u32).unwrap();
        let (Wire(coord), _) = bytes.deserialize::<Wire<CoordType>>().unwrap();
        assert_eq!(coord, CoordType::Window);
        let (Wire(granularity), _) = bytes.deserialize::<Wire<Granularity>>().unwrap();
        assert_eq!(granularity, Granularity::Word);
        let bytes = to_bytes(context, &Wire(Role::Application)).unwrap();
        assert_eq!(bytes.deserialize::<u32>().unwrap().0, 75);
        let mut set = StateSet::from(State::Focused);
        set.insert(State::Required);
        let bytes = to_bytes(context, &Wire(set)).unwrap();
        let words = bytes.deserialize::<Vec<u32>>().unwrap().0;
        assert_eq!(words, [set.bits() as u32, (set.bits() >> 32) as u32]);
        assert!(words.iter().all(|word| *word != 0));
    }

    #[test]
    fn event_body_keeps_text_and_empty_properties() {
        type Body<'a> = (
            &'a str,
            i32,
            i32,
            Variant<'a>,
            BTreeMap<&'a str, Variant<'a>>,
        );
        let body = EventBody {
            kind: "insert",
            detail1: 2,
            detail2: 3,
            any_data: "文件夹".into(),
            ..Default::default()
        };
        let bytes = to_bytes(Context::new(LE, 0), &body).unwrap();
        let ((kind, offset, length, text, properties), _) = bytes.deserialize::<Body>().unwrap();
        assert_eq!((kind, offset, length), ("insert", 2, 3));
        assert_eq!(text, Variant::from("文件夹"));
        assert!(properties.is_empty());
    }
}
