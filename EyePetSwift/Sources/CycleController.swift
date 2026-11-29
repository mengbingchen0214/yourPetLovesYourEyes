import Foundation

/// The 20-20-20 rhythm: a long "work" phase, then a 20-second rest.
///
/// A plain `Timer` on the main run loop is enough; there is no need for the
/// clock abstraction the Rust version carried around, and no 1-second poll
/// to discover a state change -- the timer IS the state change.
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

    private func scheduleTimer() {
        timer?.invalidate()
        timer = Timer.scheduledTimer(withTimeInterval: 1, repeats: true) { [weak self] _ in
            self?.secondElapsed()
        }
    }

    private func secondElapsed() {
        remaining -= 1
        if remaining <= 0 {
            switch phase {
            case .work:
                phase = .rest
                remaining = restSeconds
                onPhaseChange?(.rest)
            case .rest:
                phase = .work
                remaining = workSeconds
                onPhaseChange?(.work)
            }
        }
        fireTick()
    }

    private func fireTick() {
        onTick?(remaining, phase)
    }
}
