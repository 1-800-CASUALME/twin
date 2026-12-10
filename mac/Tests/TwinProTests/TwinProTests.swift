import Foundation
import Testing
@testable import TwinPro

/// Answers every request as if the Mac were offline, so no test reaches Polar.
private struct OfflineTransport: HTTPTransport {
    func send(_ request: URLRequest) async throws -> (Data, HTTPURLResponse) {
        throw URLError(.notConnectedToInternet)
    }
}

/// A key that Polar accepted for `benefitID` the last time it was checked.
private func activated(benefitID: String) -> StoredLicense {
    StoredLicense(
        key: "TWIN-TEST-KEY",
        activationID: "activation",
        lastGood: LicenseKeyInfo(id: "key", benefitID: benefitID),
        lastGoodAt: Date()
    )
}

@MainActor
private func pro(_ license: StoredLicense?, sourceBuild: Bool = false) -> Pro {
    Pro(config: .twin, store: MemoryLicenseStore(license: license), transport: OfflineTransport(), sourceBuild: sourceBuild)
}

@Suite("Twin Pro") @MainActor struct TwinProTests {
    @Test func freeUnlocksNothing() {
        let free = pro(nil)
        #expect(!free.isActive)
        for feature in ProFeature.allCases {
            #expect(!free.has(feature))
        }
    }

    @Test func aTwinKeyUnlocksEveryFeature() {
        let paid = pro(activated(benefitID: PolarIDs.benefit))
        #expect(paid.isActive)
        for feature in ProFeature.allCases {
            #expect(paid.has(feature))
        }
    }

    @Test func anotherAppsKeyUnlocksNothing() {
        let other = pro(activated(benefitID: "11111111-1111-1111-1111-111111111111"))
        #expect(!other.isActive)
        #expect(!other.has(.machines))
    }

    @Test func aSourceBuildUnlocksLocalFeaturesButHasNoKey() {
        let source = pro(nil, sourceBuild: true)
        #expect(source.has(.conflicts))
        #expect(!source.isActive)
        #expect(source.licenseKey == nil)
    }

    @Test func theBenefitUnlocksExactlyTheFeatureList() throws {
        let benefit = try #require(ProConfig.twin.benefits.first)
        #expect(ProConfig.twin.benefits.count == 1)
        #expect(benefit.unlocks == Set(ProFeature.allCases.map(\.rawValue)))
        #expect(benefit.plan == .oneTime)
    }

    /// Catches a bad paste: Polar ids are UUIDs, and a sandbox config needs a sandbox link.
    @Test func theConfigIsWellFormed() {
        let config = ProConfig.twin
        #expect(UUID(uuidString: config.organizationID) != nil)
        #expect(config.benefits.allSatisfy { UUID(uuidString: $0.id) != nil })
        #expect(config.checkoutURL.scheme == "https")
        if config.sandbox {
            #expect(config.checkoutURL.host?.hasPrefix("sandbox") == true)
        }
        #expect(config.customerPortalURL != nil)
    }
}
