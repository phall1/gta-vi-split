import Foundation
import HealthKit

/// What the Rust core asks HealthKit to save (Effect::SaveWorkout).
struct WorkoutExport {
    let title: String
    let start: Date
    let end: Date
    let kcal: Double
    let sets: Int
    let reps: Int
    let volumeLb: Double

    init?(_ json: [String: Any]) {
        guard let title = json["title"] as? String,
              let start = json["start"] as? Double,
              let end = json["end"] as? Double else { return nil }
        self.title = title
        // Keep the real end; pad very short runs backwards to a one-minute
        // workout rather than dating anything in the future.
        self.end = Date(timeIntervalSince1970: end)
        self.start = Date(timeIntervalSince1970: min(start, end - 60))
        kcal = json["kcal"] as? Double ?? 0
        sets = json["sets"] as? Int ?? 0
        reps = json["reps"] as? Int ?? 0
        volumeLb = json["volume_lb"] as? Double ?? 0
    }
}

/// Every HealthKit call the app makes. Each method returns a HostEvent as a
/// JSON-ready dictionary; failures become events too, never crashes.
final class HealthBridge: @unchecked Sendable {
    private let store = HKHealthStore()

    private var available: Bool { HKHealthStore.isHealthDataAvailable() }

    private let writeTypes: Set<HKSampleType> = [
        HKObjectType.workoutType(),
        HKQuantityType(.activeEnergyBurned),
    ]

    private let readTypes: Set<HKObjectType> = [
        HKObjectType.workoutType(),
        HKQuantityType(.heartRate),
        HKQuantityType(.restingHeartRate),
        HKQuantityType(.activeEnergyBurned),
        HKQuantityType(.bodyMass),
        HKQuantityType(.stepCount),
    ]

    private func access(_ value: String) -> [String: Any] {
        ["type": "health_access", "access": value]
    }

    /// HealthKit hides read permission by design; write permission for
    /// workouts is the one answer it gives, so that is what we report.
    private func writeAccess() -> String {
        switch store.authorizationStatus(for: HKObjectType.workoutType()) {
        case .sharingAuthorized: return "Authorized"
        case .sharingDenied: return "Denied"
        default: return "Unknown"
        }
    }

    func currentAccess() async -> [String: Any] {
        guard available else { return access("Unavailable") }
        return access(writeAccess())
    }

    func requestAccess() async -> [String: Any] {
        guard available else { return access("Unavailable") }
        do {
            try await store.requestAuthorization(toShare: writeTypes, read: readTypes)
            let answer = writeAccess()
            return access(answer == "Unknown" ? "Denied" : answer)
        } catch {
            return access("Denied")
        }
    }

    func save(_ w: WorkoutExport) async -> [String: Any] {
        guard available else { return saved(false, "Apple Health isn't available on this device.") }
        let config = HKWorkoutConfiguration()
        config.activityType = .traditionalStrengthTraining
        config.locationType = .indoor
        let builder = HKWorkoutBuilder(healthStore: store, configuration: config, device: .local())
        do {
            try await builder.beginCollection(at: w.start)
            // Write permission is per type: Workouts can be on while Active Energy is off.
            let energyType = HKQuantityType(.activeEnergyBurned)
            if store.authorizationStatus(for: energyType) == .sharingAuthorized, w.kcal > 0 {
                let energy = HKQuantitySample(
                    type: energyType,
                    quantity: HKQuantity(unit: .kilocalorie(), doubleValue: w.kcal),
                    start: w.start,
                    end: w.end
                )
                try await builder.addSamples([energy])
            }
            try await builder.addMetadata([
                HKMetadataKeyIndoorWorkout: true,
                "GVSSession": w.title,
                "GVSSets": w.sets,
                "GVSReps": w.reps,
                "GVSVolumeLb": w.volumeLb,
            ])
            try await builder.endCollection(at: w.end)
            _ = try await builder.finishWorkout()
            return saved(true, "")
        } catch {
            builder.discardWorkout()
            return saved(false, error.localizedDescription)
        }
    }

    private func saved(_ ok: Bool, _ message: String) -> [String: Any] {
        ["type": "workout_saved", "ok": ok, "message": message]
    }

    // MARK: Reading

    func read() async -> [String: Any] {
        var data: [String: Any] = ["workouts": await workouts()]
        data["heart_rate_bpm"] = await latest(.heartRate, unit: HKUnit.count().unitDivided(by: .minute()))
        data["resting_hr_bpm"] = await latest(.restingHeartRate, unit: HKUnit.count().unitDivided(by: .minute()))
        data["body_mass_kg"] = await latest(.bodyMass, unit: .gramUnit(with: .kilo))
        data["active_kcal_today"] = await todaySum(.activeEnergyBurned, unit: .kilocalorie())
        data["steps_today"] = await todaySum(.stepCount, unit: .count())
        return ["type": "health_data", "data": data]
    }

    private func workouts() async -> [[String: Any]] {
        let query = HKSampleQueryDescriptor(
            predicates: [.workout()],
            sortDescriptors: [SortDescriptor(\.startDate, order: .reverse)],
            limit: 10
        )
        guard let results = try? await query.result(for: store) else { return [] }
        let me = Bundle.main.bundleIdentifier
        return results.map { w in
            let ours = w.sourceRevision.source.bundleIdentifier == me
            let kcal = w.statistics(for: HKQuantityType(.activeEnergyBurned))?.sumQuantity()?.doubleValue(for: .kilocalorie()) ?? 0
            return [
                "name": ours ? (w.metadata?["GVSSession"] as? String ?? w.metadata?["GVSMission"] as? String ?? "GTA VI Split") : Self.name(w.workoutActivityType),
                "start": w.startDate.timeIntervalSince1970,
                "minutes": w.duration / 60,
                "kcal": kcal,
                "ours": ours,
            ]
        }
    }

    private func latest(_ id: HKQuantityTypeIdentifier, unit: HKUnit) async -> Double? {
        let query = HKSampleQueryDescriptor(
            predicates: [.quantitySample(type: HKQuantityType(id))],
            sortDescriptors: [SortDescriptor(\.endDate, order: .reverse)],
            limit: 1
        )
        return try? await query.result(for: store).first?.quantity.doubleValue(for: unit)
    }

    private func todaySum(_ id: HKQuantityTypeIdentifier, unit: HKUnit) async -> Double? {
        let start = Calendar.current.startOfDay(for: Date())
        let today = HKQuery.predicateForSamples(withStart: start, end: nil)
        let query = HKStatisticsQueryDescriptor(
            predicate: .quantitySample(type: HKQuantityType(id), predicate: today),
            options: .cumulativeSum
        )
        return try? await query.result(for: store)?.sumQuantity()?.doubleValue(for: unit)
    }

    private static func name(_ type: HKWorkoutActivityType) -> String {
        switch type {
        case .walking: return "Walk"
        case .running: return "Run"
        case .cycling: return "Ride"
        case .swimming: return "Swim"
        case .traditionalStrengthTraining, .functionalStrengthTraining: return "Strength Training"
        case .highIntensityIntervalTraining: return "HIIT"
        case .yoga: return "Yoga"
        default: return "Workout"
        }
    }
}
