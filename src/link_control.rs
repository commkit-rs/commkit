use crate::DataLink;

/// Physical settings stay typed all the way down to the driver.
pub trait ConfigurableLink: DataLink {
    fn verify_config(&self, config: &Self::PhysicalConfig) -> Result<(), Self::Error>;
    /// Apply only with TX drained. Leave the current settings intact on error.
    fn apply_config(&mut self, config: &Self::PhysicalConfig) -> Result<(), Self::Error>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinkProfile<C> {
    pub id: u32,
    pub config: C,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkControlError {
    InvalidProfiles,
    UnsupportedMode,
    NotVerified,
    ApplyFailed,
}

/// An opaque profile ID can represent any configuration, including multiple bit rates.
pub trait LinkControl {
    fn verify_mode(&mut self, id: u32) -> Result<(), LinkControlError>;
    fn verified_mode(&self) -> Option<u32>;
    fn cancel_verification(&mut self);
    fn transition(&mut self) -> Result<(), LinkControlError>;
    fn restore_default(&mut self) -> Result<(), LinkControlError>;
}

pub struct ProfiledLink<L: ConfigurableLink>
where
    L::PhysicalConfig: 'static,
{
    link: L,
    profiles: &'static [LinkProfile<L::PhysicalConfig>],
    active: usize,
    verified: Option<usize>,
}

impl<L: ConfigurableLink> ProfiledLink<L>
where
    L::PhysicalConfig: 'static,
{
    /// The caller starts the device in the first profile.
    pub fn new(
        link: L,
        profiles: &'static [LinkProfile<L::PhysicalConfig>],
    ) -> Result<Self, LinkControlError> {
        if profiles.is_empty()
            || profiles.iter().enumerate().any(|(i, p)| {
                profiles[..i].iter().any(|other| other.id == p.id)
                    || link.verify_config(&p.config).is_err()
            })
        {
            return Err(LinkControlError::InvalidProfiles);
        }
        Ok(Self {
            link,
            profiles,
            active: 0,
            verified: None,
        })
    }

    pub fn active_profile(&self) -> &LinkProfile<L::PhysicalConfig> {
        &self.profiles[self.active]
    }

    pub fn inner(&self) -> &L {
        &self.link
    }

    /// For driver operations such as draining TX and shutdown.
    pub fn inner_mut(&mut self) -> &mut L {
        &mut self.link
    }

    pub fn into_inner(self) -> L {
        self.link
    }

    fn apply(&mut self, index: usize) -> Result<(), LinkControlError> {
        if index != self.active {
            self.link
                .apply_config(&self.profiles[index].config)
                .map_err(|_| LinkControlError::ApplyFailed)?;
            self.active = index;
        }
        Ok(())
    }
}

impl<L: ConfigurableLink> LinkControl for ProfiledLink<L>
where
    L::PhysicalConfig: 'static,
{
    fn verify_mode(&mut self, id: u32) -> Result<(), LinkControlError> {
        self.verified = None;
        let index = self
            .profiles
            .iter()
            .position(|p| p.id == id)
            .ok_or(LinkControlError::UnsupportedMode)?;
        self.link
            .verify_config(&self.profiles[index].config)
            .map_err(|_| LinkControlError::UnsupportedMode)?;
        self.verified = Some(index);
        Ok(())
    }

    fn verified_mode(&self) -> Option<u32> {
        self.verified.map(|i| self.profiles[i].id)
    }

    fn cancel_verification(&mut self) {
        self.verified = None;
    }

    fn transition(&mut self) -> Result<(), LinkControlError> {
        let index = self.verified.take().ok_or(LinkControlError::NotVerified)?;
        self.apply(index)
    }

    fn restore_default(&mut self) -> Result<(), LinkControlError> {
        self.cancel_verification();
        self.apply(0)
    }
}

impl<L: ConfigurableLink> DataLink for ProfiledLink<L>
where
    L::PhysicalConfig: 'static,
{
    type Packet = L::Packet;
    type PhysicalConfig = L::PhysicalConfig;
    type Error = L::Error;

    fn send(&mut self, packet: &Self::Packet) -> Result<(), Self::Error> {
        self.link.send(packet)
    }

    fn recv(&mut self) -> Result<Option<Self::Packet>, Self::Error> {
        self.link.recv()
    }

    fn link_control(&mut self) -> Option<&mut dyn LinkControl> {
        Some(self)
    }
}
