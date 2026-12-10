@_exported import ProKit
import Foundation

// Twin Pro: the Polar settings and the names of what Pro unlocks. Nothing here is secret.
//
// ============================================================================================
// PASTE YOUR POLAR SANDBOX IDS HERE, one line each. Until then Twin builds and runs:
// Buy opens the wagtai storefront on sandbox.polar.sh, and no key activates.
// ============================================================================================
enum PolarIDs {
    /// Catalog › Benefits › the Twin "License Keys" benefit (prefix TWIN). A UUID.
    static let benefit = "5502a2e9-b957-470a-8d03-883023a7ce43"
    /// Catalog › Products › Twin Pro, $29 one-time.
    static let product = "a5443317-9f72-40a9-adce-d388e057bfee"
    /// Catalog › Products › the $59 bundle, which carries all four apps' benefits.
    static let bundleProduct = "cc5fbdad-4562-488b-8f8b-2fee706bf9fa"
    /// Catalog › Checkout Links › the link for the Twin Pro product.
    static let checkoutURL = "https://sandbox-api.polar.sh/v1/checkout-links/polar_cl_MSjAr1TOslostyeEDRVBIED5Y70qFEl39f6k71gSuQZ/redirect"
}

/// What the one-time Twin Pro licence unlocks, from the README's Free and Pro proposal.
/// Everything Twin does today stays free: two machines, every engine, scheduled sync
/// (`twin-sync.timer`), diagnose and fixes. So nothing that exists today is on this list.
///
/// The hosted extras in the proposal (sync away from home through a relay, a hosted history
/// server) need a server. They will be a subscription benefit that unlocks "cloud", checked
/// by that server with `pro.licenseKey`, not by the app.
public enum ProFeature: String, CaseIterable, Sendable {
    /// A third machine and more. Twin syncs two today. Not built yet.
    case machines
    /// AI help with sync conflicts. Not built yet.
    case conflicts
}

extension ProConfig {
    public static let twin = ProConfig(
        appName: "Twin",
        organizationID: "b105310a-3f1c-46ad-af23-65b55c76e9dd",
        organizationSlug: "wagtai",
        benefits: [
            ProBenefit(
                id: PolarIDs.benefit,
                plan: .oneTime,
                unlocks: Set(ProFeature.allCases.map(\.rawValue)),
                productIDs: [PolarIDs.product, PolarIDs.bundleProduct]
            ),
        ],
        checkoutURL: URL(string: PolarIDs.checkoutURL) ?? URL(string: "https://sandbox.polar.sh/wagtai")!,
        sandbox: true // sandbox ids above; switch to false with production ids
        // officialTeamID: set it to the Apple team id that signs releases once there is a
        // Developer ID. Until then nothing counts as a source build, so Pro stays locked
        // without a key in every build, the Homebrew one included.
    )
}

extension Pro {
    /// Whether a Twin Pro feature is on: an active key, or a source build once
    /// `officialTeamID` is set. Hosted features are the server's decision, never this.
    public func has(_ feature: ProFeature) -> Bool {
        has(feature.rawValue)
    }
}
