//! Object-capability semantics.

/// Meaning of authority-bearing references.
pub trait CapabilityAlg {
    type Capability;
    type Resource;
    type Authority;
    type Operation;

    /// Laws:
    /// - authority is conveyed only by possession of a capability.
    /// - a capability designates both a resource and the authority over it.
    /// - permission is checked against the capability itself, not ambient identity.
    fn resource(&self, capability: &Self::Capability) -> Self::Resource;
    fn authority(&self, capability: &Self::Capability) -> Self::Authority;
    fn permits(&self, capability: &Self::Capability, operation: &Self::Operation) -> bool;
}

/// Meaning of deriving weaker capabilities from stronger ones.
pub trait AttenuationAlg {
    type Capability;
    type Attenuation;

    /// Laws:
    /// - attenuation never increases authority.
    /// - an attenuated capability remains valid for the same resource or a strict subresource.
    /// - delegation is attenuation plus transfer, not ambient policy lookup.
    fn attenuate(
        &self,
        capability: &Self::Capability,
        attenuation: Self::Attenuation,
    ) -> Self::Capability;
}

/// Meaning of capability handoff across authority boundaries.
pub trait CapabilityClaimAlg {
    type Capability;
    type Claim;

    /// Laws:
    /// - a claim is a transferable wrapper for capability bootstrap.
    /// - consuming a single-use claim yields the delegated capability exactly once.
    /// - claims do not create new authority; they only convey existing capability.
    fn mint_claim(&self, capability: &Self::Capability, single_use: bool) -> Self::Claim;
    fn consume_claim(&self, claim: Self::Claim) -> Option<Self::Capability>;
}

/// Meaning of capability invalidation.
pub trait RevocationAlg {
    type Capability;

    /// Laws:
    /// - revocation removes future authority without retroactively changing past effects.
    /// - revoking a parent capability invalidates every derived capability that depends on it.
    fn revoke(&self, capability: &Self::Capability);
    fn is_revoked(&self, capability: &Self::Capability) -> bool;
}
