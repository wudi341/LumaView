//! GPUI 0.3 portal API subset. Keep the actual connections, requests,
//! power profile subscriptions and their lifetimes in ashpd 0.14 / zbus 6.
#![cfg(any(target_os = "linux", target_os = "freebsd"))]
#![forbid(unsafe_code)]

pub use portal::{ActivationToken, Error, Uri, WindowIdentifier};

pub mod desktop {
    pub use portal::desktop::{Request, ResponseError, file_chooser, open_uri, settings};

    pub mod inhibit {
        pub use portal::desktop::inhibit::{InhibitOptions, InhibitProxy};

        // GPUI spells the new bitflags constant as InhibitFlags::Suspend.
        pub enum InhibitFlags {
            Suspend,
        }

        impl From<InhibitFlags> for portal::desktop::inhibit::InhibitFlags {
            fn from(value: InhibitFlags) -> Self {
                match value {
                    InhibitFlags::Suspend => Self::SUSPEND,
                }
            }
        }
    }
}

pub mod enumflags2 {
    pub use portal::desktop::inhibit::InhibitFlags as BitFlags;
}

#[cfg(test)]
mod tests {
    use super::{
        desktop::inhibit::InhibitFlags,
        enumflags2::BitFlags,
        zbus::{Connection, Proxy, fdo::PropertiesProxy, proxy::Builder, proxy::CacheProperties},
    };

    #[test]
    fn suspend_does_not_request_logout_or_screen_inhibition() {
        assert_eq!(BitFlags::from(InhibitFlags::Suspend).bits(), 4);
    }

    #[test]
    fn power_proxy_builders_preserve_validation_and_read_the_bus()
    -> Result<(), Box<dyn std::error::Error>> {
        // CI uses dbus-run-session. This only reads the daemon's public
        // capabilities and never changes a system power profile.
        futures_lite::future::block_on(async {
            let connection = Connection::session().await?;
            let builder = || Builder::<Proxy<'_>>::new(&connection);
            assert!(builder().destination("not a service").is_err());
            assert!(builder().path("relative").is_err());
            assert!(builder().interface("not an interface").is_err());
            let daemon = "org.freedesktop.DBus";
            let path = "/org/freedesktop/DBus";
            let proxy = builder()
                .destination(daemon)?
                .path(path)?
                .interface(daemon)?
                .cache_properties(CacheProperties::No)
                .build()
                .await?;
            let properties = PropertiesProxy::builder(&connection)
                .destination(daemon)?
                .path(path)?
                .build()
                .await?;
            let features: Vec<String> = proxy.get_property("Features").await?;
            let raw = properties.get(daemon.try_into()?, "Features").await?;
            assert_eq!(features, Vec::<String>::try_from(raw)?);
            Ok(())
        })
    }
}

pub mod zbus {
    pub use portal::zbus::{Connection, Proxy};

    pub mod fdo {
        use super::{Connection, proxy::Builder};

        pub struct PropertiesProxy;
        impl PropertiesProxy {
            pub fn builder<'a>(
                connection: &Connection,
            ) -> Builder<'a, portal::zbus::fdo::PropertiesProxy<'a>> {
                Builder(portal::zbus::fdo::PropertiesProxy::builder(connection))
            }
        }
    }

    pub mod proxy {
        pub use portal::zbus::proxy::CacheProperties;
        use portal::zbus::{
            Connection, ObjectPath, Proxy, Result,
            names::{BusName, InterfaceName},
            proxy::{self, Defaults},
        };

        pub struct Builder<'a, T>(pub(super) proxy::Builder<'a, T>);

        impl<'a, T: Defaults + From<Proxy<'a>>> Builder<'a, T> {
            pub fn new(connection: &Connection) -> Self {
                Self(proxy::Builder::new(connection))
            }

            // zbus 6 normally checks errors on build. Preserve the earlier
            // API's error timing by parsing each name at the call site.
            pub fn destination(self, name: &'a str) -> Result<Self> {
                Ok(Self(self.0.destination(BusName::try_from(name)?)))
            }

            pub fn path(self, path: &'a str) -> Result<Self> {
                Ok(Self(self.0.path(ObjectPath::try_from(path)?)))
            }

            pub fn interface(self, name: &'a str) -> Result<Self> {
                Ok(Self(self.0.interface(InterfaceName::try_from(name)?)))
            }

            pub fn cache_properties(self, mode: CacheProperties) -> Self {
                Self(self.0.cache_properties(mode))
            }

            pub async fn build(self) -> Result<T> {
                self.0.build().await
            }
        }
    }
}
