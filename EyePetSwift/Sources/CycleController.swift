import Foundation

/// Port of Electron `web/lib/cycle.js`. The 20-20-20 rhythm: a long
/// "work" phase, then a 20-second rest.
enum CyclePhase {
    case work
    case rest
}

/// GDLTDD skeleton — the pure contract for anything that drives a
/// work/rest cycle. Conforming to this protocol IS agreeing to the
/// design; the compiler lists every missing member.
///
/// `Timer`-driven production uses `CycleController`; headless tests may
/// use a future `MockCycleController` that records phase transitions
/// without sleeping.
protocol CycleControlling {
    // MARK: - Observable state

    /// Current phase (work / rest).
    var phase: CyclePhase { get }
    /// Seconds remaining in the current phase.
    var remaining: Int { get }
    /// True when the cycle is paused.
    var isPaused: Bool { get }

    // MARK: - Callbacks (injected by the owner, e.g. AppDelegate)

    /// Fires on every phase flip, with the new phase.
    var onPhaseChange: ((CyclePhase) -> Void)? { get set }
    /// Fires roughly once a second so the menu can show a countdown.
    var onTick: ((Int, CyclePhase) -> Void)? { get set }

    // MARK: - Commands

    /// Start the internal timer loop on the main run loop.
    func start()
    /// Pauses if running, resumes if paused.
    func togglePause()
    /// Advance the countdown by `seconds`. Returns every phase that
    /// flipped during the call (empty when no flip). Production calls
    /// `advance(seconds: 1)` once a second; headless tests jump forward
    /// by arbitrary amounts to hit phase boundaries without waiting.
    @discardableResult
    func advance(seconds: Int) -> [CyclePhase]
}

/// The Timer-driven production implementation of `CycleControlling`.
///
/// Phase / remaining updates are pure logic in `advance(seconds:)` —
/// headless tests drive that directly. A Timer on the main run loop calls
/// it once a second in production; no clock abstraction is needed beyond
/// that because the 1-second tick IS the domain clock.
final class CycleController: CycleControlling {

    private(set) var phase: CyclePhase = .work
    private(set) var remaining: Int
    private(set) var isPaused = false
    private var timer: Timer?

    var onPhaseChange: ((CyclePhase) -> Void)?
    var onTick: ((Int, CyclePhase) -> Void)?

    private var workSeconds: Int
    private let restSeconds: Int

    init(workSeconds: Int = 20 * 60, restSeconds: Int = 20) {
        self.workSeconds = workSeconds
        self.restSeconds = restSeconds
        self.remaining = workSeconds
    }

    /// Update the work-phase duration. When called during the work phase
    /// we clamp `remaining` to the new ceiling so the next tick doesn't
    /// carry over stale time; during rest the change takes effect on the
    /// next cycle naturally. Paused state is preserved.
    func configureWorkSeconds(_ seconds: Int) {
        workSeconds = max(1, seconds)
        if phase == .work, remaining > workSeconds {
            remaining = workSeconds
            fireTick()
        }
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
    @discardableResult
    func advance(seconds: Int) -> [CyclePhase] {
        guard !isPaused, seconds > 0 else {
            fireTick()
            return []
        }
        var flips: [CyclePhase] = []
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
