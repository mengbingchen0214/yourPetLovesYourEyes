import Foundation

/// The 20-20-20 rhythm: a long "work" phase, then a 20-second rest.
///
/// Phase / remaining updates are pure logic in `advance(seconds:)` —
/// headless tests drive that directly. A Timer on the main run loop calls
/// it once a second in production; no clock abstraction is needed beyond
/// that because the 1-second tick IS the domain clock.
final class CycleController {
    enum Phase {
        case work
        case rest
    }

    private(set) var phase: Phase = .work
    private(set) var remaining: Int
    private(set) var isPaused = false
    private var timer: Timer?

    /// Called when the phase flips, with the new phase.
    var onPhaseChange: ((Phase) -> Void)?
    /// Called roughly once a second so the menu can show a countdown.
    var onTick: ((Int, Phase) -> Void)?

    private let workSeconds: Int
    private let restSeconds: Int

    init(workSeconds: Int = 20 * 60, restSeconds: Int = 20) {
        self.workSeconds = workSeconds
        self.restSeconds = restSeconds
        self.remaining = workSeconds
    }

    func start() {
        scheduleTimer()
        fireTick()
    }

    func togglePause() {
        isPaused.toggle()
        if isPaused {
            timer?.invalidate()
            timer = nil
        } else {
            scheduleTimer()
        }
        fireTick()
    }

    // MARK: - Pure advance (headless-testable domain logic)

    /// Advance the countdown by `seconds`. When `remaining` hits zero we
    /// flip phase and reset to the other phase's duration. Calls
    /// `onPhaseChange` exactly once per flip (never per-second per phase).
    ///
    /// Production uses `advance(seconds: 1)` once a second from a Timer.
    /// Headless tests may jump forward by arbitrary seconds to exercise
    /// the phase-flip boundaries without waiting.
    ///
    /// Returns the phase transitions that happened during this call
    /// (empty when no flip occurred).
    @discardableResult
    func advance(seconds: Int) -> [Phase] {
        guard !isPaused, seconds > 0 else {
            fireTick()
            return []
        }
        var flips: [Phase] = []
        var delta = seconds
        while delta > 0 {
            if remaining > delta {
                remaining -= delta
                delta = 0
            } else {
                delta -= remaining
                switch phase {
                case .work:
                    phase = .rest
                    remaining = restSeconds
                case .rest:
                    phase = .work
                    remaining = workSeconds
                }
                flips.append(phase)
                onPhaseChange?(phase)
            }
        }
        fireTick()
        return flips
    }

    // MARK: - Timer glue (production only)

    private func scheduleTimer() {
        timer?.invalidate()
        timer = Timer.scheduledTimer(withTimeInterval: 1, repeats: true) { [weak self] _ in
            self?.advance(seconds: 1)
        }
    }

    private func fireTick() {
        onTick?(remaining, phase)
    }
}
