//! Optional services supplied by an embedding host.

#[derive(Default)]
pub struct Services {
    /// Identity of this distribution; `None` keeps MaterialCraft's identity.
    pub branding: Option<crate::Branding>,
}
