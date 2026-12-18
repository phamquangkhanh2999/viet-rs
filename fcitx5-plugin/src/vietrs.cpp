#include "vietrs.h"

#include <cstring>
#include <fcitx-utils/key.h>
#include <fcitx/inputpanel.h>
#include <fcitx/text.h>

namespace fcitx {

namespace {
constexpr size_t kBufCap = 256;
} // namespace

VietRsEngineAddon::VietRsEngineAddon(Instance *instance)
    : instance_(instance),
      factory_([](InputContext &) { return new VietRsState(); }) {
    instance_->inputContextManager().registerProperty("vietrsState", &factory_);
}

void VietRsEngineAddon::activate(const InputMethodEntry &, InputContextEvent &event) {
    auto *ic = event.inputContext();
    auto *state = ic->propertyFor(&factory_);
    viet_rs_engine_reload_config(state->engine());
}

void VietRsEngineAddon::deactivate(const InputMethodEntry &, InputContextEvent &event) {
    auto *ic = event.inputContext();
    auto *state = ic->propertyFor(&factory_);
    flushAndClear(ic, state->engine());
}

void VietRsEngineAddon::reset(const InputMethodEntry &, InputContextEvent &event) {
    auto *ic = event.inputContext();
    auto *state = ic->propertyFor(&factory_);
    viet_rs_engine_reset(state->engine());
    clearPreedit(ic);
}

void VietRsEngineAddon::reloadConfig() {
    instance_->inputContextManager().foreach ([this](InputContext *ic) {
        auto *state = ic->propertyFor(&factory_);
        viet_rs_engine_reload_config(state->engine());
        return true;
    });
}

void VietRsEngineAddon::setPreedit(InputContext *ic, VietRsEngine *engine, const char *text) {
    Text preedit;
    if (text && text[0] != '\0') {
        auto format = viet_rs_engine_preedit_underline(engine)
                          ? TextFormatFlag::Underline
                          : TextFormatFlag::NoFlag;
        preedit.append(text, format);
        preedit.setCursor(static_cast<int>(std::strlen(text)));
    }

    if (ic->capabilityFlags().test(CapabilityFlag::Preedit)) {
        ic->inputPanel().setClientPreedit(preedit);
        ic->updatePreedit();
    } else {
        ic->inputPanel().setPreedit(preedit);
        ic->updateUserInterface(UserInterfaceComponent::InputPanel);
    }
}

void VietRsEngineAddon::clearPreedit(InputContext *ic) {
    ic->inputPanel().reset();
    ic->updatePreedit();
    ic->updateUserInterface(UserInterfaceComponent::InputPanel);
}

void VietRsEngineAddon::flushAndClear(InputContext *ic, VietRsEngine *engine) {
    if (viet_rs_engine_is_empty(engine)) {
        return;
    }
    char buf[kBufCap];
    size_t len = viet_rs_engine_flush(engine, buf, sizeof(buf));
    clearPreedit(ic);
    if (len > 0) {
        ic->commitString(buf);
    }
}

void VietRsEngineAddon::keyEvent(const InputMethodEntry &, KeyEvent &keyEvent) {
    if (keyEvent.isRelease()) {
        return;
    }

    auto *ic = keyEvent.inputContext();
    auto *state = ic->propertyFor(&factory_);
    auto *engine = state->engine();

    // Respect per-app auto-English rules (if configured in ~/.config/viet-rs/config.conf)
    if (viet_rs_engine_is_auto_english_app(engine, ic->program().c_str())) {
        flushAndClear(ic, engine);
        return;
    }

    const Key key = keyEvent.key();

    // Ignore pure modifier presses
    if (key.isModifier()) {
        return;
    }

    // Any Ctrl / Alt / Super shortcut -> commit active word first and pass shortcut through
    const KeyStates mods = key.states() & KeyStates{KeyState::Ctrl, KeyState::Alt, KeyState::Super};
    if (mods != KeyState::NoState) {
        flushAndClear(ic, engine);
        return;
    }

    // Backspace inside active preedit
    if (key.check(FcitxKey_BackSpace)) {
        char buf[kBufCap];
        if (viet_rs_engine_backspace(engine, buf, sizeof(buf))) {
            if (buf[0] == '\0') {
                clearPreedit(ic);
            } else {
                setPreedit(ic, engine, buf);
            }
            keyEvent.filterAndAccept();
        }
        return;
    }

    // Escape cancels current preedit cleanly
    if (key.check(FcitxKey_Escape)) {
        if (!viet_rs_engine_is_empty(engine)) {
            viet_rs_engine_reset(engine);
            clearPreedit(ic);
            keyEvent.filterAndAccept();
        }
        return;
    }

    // Printable ASCII character
    const uint32_t ch = Key::keySymToUnicode(key.sym());
    if (ch >= 0x20 && ch < 0x7F) {
        char buf[kBufCap];
        VietRsAction action = viet_rs_engine_process_char(engine, ch, buf, sizeof(buf));
        switch (action) {
        case VIET_RS_PASS_THROUGH:
            return;
        case VIET_RS_UPDATE_PREEDIT:
            setPreedit(ic, engine, buf);
            keyEvent.filterAndAccept();
            return;
        case VIET_RS_COMMIT:
            clearPreedit(ic);
            if (buf[0] != '\0') {
                ic->commitString(buf);
            }
            // Let the separator key (space, punctuation, brackets, etc.) pass through natively
            return;
        }
    }

    // Non-printable navigation/control key (Enter, Tab, Arrows, etc.) -> flush and pass through
    flushAndClear(ic, engine);
}

} // namespace fcitx

FCITX_ADDON_FACTORY(fcitx::VietRsAddonFactory);
