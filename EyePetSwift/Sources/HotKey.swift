import AppKit
import Carbon

/// Command+Shift+E toggles the pet, matching Electron `main.js:425-433`.
/// This only REGISTERS a hotkey to receive an event; it never injects input.
final class HotKey {
    private var hotKeyRef: EventHotKeyRef?
    private let onToggle: () -> Void

    init(onToggle: @escaping () -> Void) {
        self.onToggle = onToggle
    }

    func register() {
        var eventType = EventTypeSpec(
            eventClass: OSType(kEventClassKeyboard),
            eventKind: UInt32(kEventHotKeyPressed)
        )
        InstallEventHandler(
            GetApplicationEventTarget(),
            { _, _, _ in
                // The handler is per-instance; we fetch the owner from a global.
                HotKey.active?.onToggle()
                return noErr
            },
            1,
            &eventType,
            nil,
            nil
        )

        let key = EventHotKeyID(signature: OSType(0x45505431), id: 1) // "EPT1"
        RegisterEventHotKey(
            UInt32(Shortcut.togglePetKeyCode),
            UInt32(cmdKey | shiftKey),
            key,
            GetApplicationEventTarget(),
            0,
            &hotKeyRef
        )
    }

    deinit {
        if let hotKeyRef { UnregisterEventHotKey(hotKeyRef) }
    }

    /// The Carbon callback is a C function pointer and cannot capture self;
    /// a single active instance is enough for this app.
    private static weak var active: HotKey?
    func activate() { HotKey.active = self }
}
