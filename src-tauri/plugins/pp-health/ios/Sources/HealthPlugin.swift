import HealthKit
import SwiftRs
import Tauri
import UIKit
import WebKit

// Local exchange with Apple Health. Nothing here touches the network and nothing
// runs in the background: every call answers a button the user tapped.
//
// JSON contract: see src-tauri/plugins/pp-health/src/lib.rs.

private struct KindsArgs: Decodable {
  let kinds: [String]
}

private struct ReadArgs: Decodable {
  let kinds: [String]
  let days: Int?
}

private struct WriteWeightArgs: Decodable {
  let kg: Double
  let timeMs: Double?
}

private struct StatusOut: Encodable {
  let state: String
  let store: String
  let records: Bool
  let granted: [String]
}

private struct SampleOut: Encodable {
  let ms: Double
  let value: Double
}

private struct ReadOut: Encodable {
  let weights: [SampleOut]
  let heights: [SampleOut]
  let records: [String]
}

private struct OkOut: Encodable {
  let ok: Bool
}

private let allKinds = ["weight_read", "height_read", "weight_write", "records_read"]

class HealthPlugin: Plugin {
  private let store = HKHealthStore()

  // MARK: types

  private var bodyMass: HKQuantityType { HKQuantityType.quantityType(forIdentifier: .bodyMass)! }
  private var height: HKQuantityType { HKQuantityType.quantityType(forIdentifier: .height)! }

  private var clinicalTypes: [HKClinicalType] {
    [
      HKClinicalType.clinicalType(forIdentifier: .allergyRecord),
      HKClinicalType.clinicalType(forIdentifier: .conditionRecord),
      HKClinicalType.clinicalType(forIdentifier: .medicationRecord),
      HKClinicalType.clinicalType(forIdentifier: .immunizationRecord),
    ].compactMap { $0 }
  }

  /// Health Records exist only in some countries (and need the health-records entitlement).
  private var recordsSupported: Bool {
    HKHealthStore.isHealthDataAvailable() && store.supportsHealthRecords()
  }

  private func readTypes(for kind: String) -> Set<HKObjectType> {
    switch kind {
    case "weight_read": return [bodyMass]
    case "height_read": return [height]
    case "records_read": return recordsSupported ? Set(clinicalTypes) : []
    default: return []
    }
  }

  private func shareTypes(for kind: String) -> Set<HKSampleType> {
    kind == "weight_write" ? [bodyMass] : []
  }

  // MARK: status

  private func status() async -> StatusOut {
    guard HKHealthStore.isHealthDataAvailable() else {
      return StatusOut(state: "unsupported", store: "healthkit", records: false, granted: [])
    }
    var granted: [String] = []
    for kind in allKinds {
      if kind == "weight_write" {
        if store.authorizationStatus(for: bodyMass) == .sharingAuthorized { granted.append(kind) }
        continue
      }
      let read = readTypes(for: kind)
      if read.isEmpty { continue }
      // HealthKit never says whether *read* access was granted (privacy by design). "Already asked"
      // is the best signal: a denied read simply returns no data.
      if let st = try? await store.statusForAuthorizationRequest(toShare: [], read: read),
        st == .unnecessary
      {
        granted.append(kind)
      }
    }
    return StatusOut(state: "available", store: "healthkit", records: recordsSupported, granted: granted)
  }

  @objc public func status(_ invoke: Invoke) throws {
    Task { invoke.resolve(await self.status()) }
  }

  // MARK: permissions

  @objc public func requestHealthPermissions(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(KindsArgs.self)
    Task {
      guard HKHealthStore.isHealthDataAvailable() else {
        invoke.resolve(await self.status())
        return
      }
      var read = Set<HKObjectType>()
      var share = Set<HKSampleType>()
      for k in args.kinds {
        read.formUnion(self.readTypes(for: k))
        share.formUnion(self.shareTypes(for: k))
      }
      if read.isEmpty && share.isEmpty {
        invoke.resolve(await self.status())
        return
      }
      do {
        try await self.store.requestAuthorization(toShare: share, read: read)
      } catch {
        invoke.reject(error.localizedDescription)
        return
      }
      invoke.resolve(await self.status())
    }
  }

  // MARK: read

  private func quantitySamples(_ type: HKQuantityType, unit: HKUnit, days: Int) async throws
    -> [SampleOut]
  {
    try await withCheckedThrowingContinuation { cont in
      let start = Calendar.current.date(byAdding: .day, value: -days, to: Date())
      let predicate = HKQuery.predicateForSamples(withStart: start, end: nil, options: [])
      let sort = NSSortDescriptor(key: HKSampleSortIdentifierStartDate, ascending: false)
      let query = HKSampleQuery(
        sampleType: type, predicate: predicate, limit: 5000, sortDescriptors: [sort]
      ) { _, results, error in
        if let error = error {
          cont.resume(throwing: error)
          return
        }
        let out = (results as? [HKQuantitySample] ?? []).map {
          SampleOut(ms: $0.startDate.timeIntervalSince1970 * 1000, value: $0.quantity.doubleValue(for: unit))
        }
        cont.resume(returning: out)
      }
      self.store.execute(query)
    }
  }

  private func clinicalJson(_ type: HKClinicalType) async throws -> [String] {
    try await withCheckedThrowingContinuation { cont in
      let query = HKSampleQuery(
        sampleType: type, predicate: nil, limit: HKObjectQueryNoLimit, sortDescriptors: nil
      ) { _, results, error in
        if let error = error {
          cont.resume(throwing: error)
          return
        }
        let out = (results as? [HKClinicalRecord] ?? []).compactMap { rec -> String? in
          guard let data = rec.fhirResource?.data else { return nil }
          return String(data: data, encoding: .utf8)
        }
        cont.resume(returning: out)
      }
      self.store.execute(query)
    }
  }

  @objc public func read(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(ReadArgs.self)
    Task {
      guard HKHealthStore.isHealthDataAvailable() else {
        invoke.reject("unavailable")
        return
      }
      let days = min(max(args.days ?? 365, 1), 3650)
      var weights: [SampleOut] = []
      var heights: [SampleOut] = []
      var records: [String] = []
      do {
        if args.kinds.contains("weight_read") {
          weights = try await self.quantitySamples(self.bodyMass, unit: .gramUnit(with: .kilo), days: days)
        }
        if args.kinds.contains("height_read") {
          heights = try await self.quantitySamples(self.height, unit: .meterUnit(with: .centi), days: days)
        }
        if args.kinds.contains("records_read") && self.recordsSupported {
          for t in self.clinicalTypes {
            records.append(contentsOf: try await self.clinicalJson(t))
          }
        }
      } catch {
        invoke.reject(error.localizedDescription)
        return
      }
      invoke.resolve(ReadOut(weights: weights, heights: heights, records: records))
    }
  }

  // MARK: write

  @objc public func writeWeight(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(WriteWeightArgs.self)
    guard args.kg > 0, args.kg < 700 else {
      invoke.reject("invalid weight")
      return
    }
    guard HKHealthStore.isHealthDataAvailable(),
      store.authorizationStatus(for: bodyMass) == .sharingAuthorized
    else {
      invoke.reject("permission denied")
      return
    }
    let date =
      (args.timeMs ?? 0) > 0 ? Date(timeIntervalSince1970: (args.timeMs ?? 0) / 1000) : Date()
    let sample = HKQuantitySample(
      type: bodyMass,
      quantity: HKQuantity(unit: .gramUnit(with: .kilo), doubleValue: args.kg),
      start: date, end: date)
    store.save(sample) { ok, error in
      if let error = error {
        invoke.reject(error.localizedDescription)
      } else {
        invoke.resolve(OkOut(ok: ok))
      }
    }
  }

  // MARK: settings

  @objc public func openSettings(_ invoke: Invoke) throws {
    DispatchQueue.main.async {
      if let url = URL(string: "x-apple-health://") {
        UIApplication.shared.open(url, options: [:]) { _ in invoke.resolve() }
      } else {
        invoke.resolve()
      }
    }
  }

  @objc public func openStore(_ invoke: Invoke) throws {
    // Apple Health is part of iOS: nothing to install.
    invoke.resolve()
  }
}

@_cdecl("init_plugin_pp_health")
func initPlugin() -> Plugin {
  return HealthPlugin()
}
