#include "vietrs.h"

#include <cstring>
#include <string_view>
#include <utility>

#include <fcitx-utils/key.h>
#include <fcitx-utils/utf8.h>
#include <fcitx/inputpanel.h>
#include <fcitx/text.h>

namespace fcitx {

namespace {

constexpr size_t kBufCap = 256;

size_t utf8CharLen(std::string_view s) {
    return utf8::length(s.begin(), s.end());
}

// Returns {lcp_codepoints, lcp_bytes} on valid UTF-8 character boundaries.
std::pair<size_t, size_t> utf8Lcp(std::string_view a, std::string_view b) {
    size_t byte_pos = 0;
    size_t char_count = 0;
    while (byte_pos < a.size() && byte_pos < b.size()) {
        unsigned char lead = static_cast<unsigned char>(a[byte_pos]);
        size_t char_len = 1;
        if ((lead & 0x80) == 0) {
            char_len = 1;
        } else if ((lead & 0xE0) == 0xC0) {
            char_len = 2;
        } else if ((lead & 0xF0) == 0xE0) {
            char_len = 3;
        } else if ((lead & 0xF8) == 0xF0) {
            char_len = 4;
        }
        if (byte_pos + char_len > a.size() || byte_pos + char_len > b.size()) {
            break;
        }
        if (a.substr(byte_pos, char_len) != b.substr(byte_pos, char_len)) {
            break;
        }
        byte_pos += char_len;
        char_count += 1;
    }
    return {char_count, byte_pos};
}

} // namespace

VietRsEngineAddon::VietRsEngineAddon(Instance *instance)
    : instance_(instance),
      factory_([](InputContext &) { return new VietRsState(); }) {
    instance_->inputContextManager().registerProperty("vietrsState", &factory_);
}

bool VietRsEngineAddon::useDirectMode(InputContext *, VietRsEngine *) const {
    // Chromium/Electron on Wayland (text-input-v3) has asynchronous/buggy deleteSurroundingText
    // which causes duplicate/dropped characters (e.g. "maát", eaten spaces).
    // Standard in-process Fcitx5 preedit with zero delay is 100% reliable across all apps.
    return false;
}

void VietRsEngineAddon::updateDirect(
    InputContext *ic,
    VietRsState *state,
    std::string_view next_word) {
    const std::string &prev = state->committedWord();
    auto [lcp_chars, lcp_bytes] = utf8Lcp(prev, next_word);
    const size_t prev_chars = utf8CharLen(prev);
    const size_t del_chars = prev_chars - lcp_chars;
    const std::string_view suffix = next_word.substr(lcp_bytes);

    if (del_chars > 0) {
        ic->deleteSurroundingText(-static_cast<int>(del_chars), static_cast<unsigned int>(del_chars));
    }
    if (!suffix.empty()) {
        ic->commitString(std::string(suffix));
    }
    state->setCommittedWord(std::string(next_word));
}

void VietRsEngineAddon::activate(const InputMethodEntry &, InputContextEvent &event) {
    auto *ic = event.inputContext();
    auto *state = ic->propertyFor(&factory_);
    viet_rs_engine_reload_config(state->engine());
    state->clearCommittedWord();
}

void VietRsEngineAddon::deactivate(const InputMethodEntry &, InputContextEvent &event) {
    auto *ic = event.inputContext();
    auto *state = ic->propertyFor(&factory_);
    flushAndClear(ic, state);
}

void VietRsEngineAddon::reset(const InputMethodEntry &, InputContextEvent &event) {
    auto *ic = event.inputContext();
    auto *state = ic->propertyFor(&factory_);
    viet_rs_engine_reset(state->engine());
    state->clearCommittedWord();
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

void VietRsEngineAddon::flushAndClear(InputContext *ic, VietRsState *state) {
    auto *engine = state->engine();
    if (viet_rs_engine_is_empty(engine)) {
        state->clearCommittedWord();
        return;
    }

    char buf[kBufCap];
    size_t len = viet_rs_engine_flush(engine, buf, sizeof(buf));
    if (!state->committedWord().empty()) {
        if (len > 0 && std::string_view(buf, len) != state->committedWord()) {
            updateDirect(ic, state, std::string_view(buf, len));
        }
        state->clearCommittedWord();
    } else {
        clearPreedit(ic);
        if (len > 0) {
            ic->commitString(buf);
        }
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
        flushAndClear(ic, state);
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
        flushAndClear(ic, state);
        return;
    }

    const bool direct = useDirectMode(ic, engine);

    // Backspace inside active word
    if (key.check(FcitxKey_BackSpace)) {
        char buf[kBufCap];
        if (viet_rs_engine_backspace(engine, buf, sizeof(buf))) {
            if (direct || !state->committedWord().empty()) {
                updateDirect(ic, state, std::string_view(buf));
            } else if (buf[0] == '\0') {
                clearPreedit(ic);
            } else {
                setPreedit(ic, engine, buf);
            }
            keyEvent.filterAndAccept();
        }
        return;
    }

    // Escape cancels active preedit cleanly
    if (key.check(FcitxKey_Escape)) {
        if (!viet_rs_engine_is_empty(engine)) {
            if (!state->committedWord().empty()) {
                viet_rs_engine_reset(engine);
                state->clearCommittedWord();
                return;
            }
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
            if (direct) {
                updateDirect(ic, state, std::string_view(buf));
            } else {
                setPreedit(ic, engine, buf);
            }
            keyEvent.filterAndAccept();
            return;
        case VIET_RS_COMMIT:
            if (!state->committedWord().empty()) {
                if (std::string_view(buf) != state->committedWord()) {
                    updateDirect(ic, state, std::string_view(buf));
                }
                state->clearCommittedWord();
            } else {
                clearPreedit(ic);
                if (buf[0] != '\0') {
                    ic->commitString(buf);
                }
            }
            // Let separator key (space, punctuation, brackets, etc.) pass through natively
            return;
        }
    }

    // Non-printable navigation/control key (Enter, Tab, Arrows, etc.) -> flush and pass through
    flushAndClear(ic, state);
}

} // namespace fcitx

FCITX_ADDON_FACTORY(fcitx::VietRsAddonFactory);
