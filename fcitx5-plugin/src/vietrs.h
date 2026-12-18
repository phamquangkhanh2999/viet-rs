#ifndef FCITX5_VIETRS_H
#define FCITX5_VIETRS_H

#include <string>

#include <fcitx/addonfactory.h>
#include <fcitx/addoninstance.h>
#include <fcitx/addonmanager.h>
#include <fcitx/inputcontext.h>
#include <fcitx/inputcontextproperty.h>
#include <fcitx/inputmethodengine.h>
#include <fcitx/instance.h>

#include "viet_rs.h"

namespace fcitx {

class VietRsState : public InputContextProperty {
public:
    VietRsState() : engine_(viet_rs_engine_new()) {}
    ~VietRsState() override { viet_rs_engine_free(engine_); }

    VietRsState(const VietRsState &) = delete;
    VietRsState &operator=(const VietRsState &) = delete;

    VietRsEngine *engine() const { return engine_; }
    const std::string &committedWord() const { return committed_word_; }
    void setCommittedWord(std::string word) { committed_word_ = std::move(word); }
    void clearCommittedWord() { committed_word_.clear(); }

private:
    VietRsEngine *engine_;
    std::string committed_word_;
};

class VietRsEngineAddon final : public InputMethodEngineV2 {
public:
    explicit VietRsEngineAddon(Instance *instance);
    ~VietRsEngineAddon() override = default;

    void activate(const InputMethodEntry &entry, InputContextEvent &event) override;
    void deactivate(const InputMethodEntry &entry, InputContextEvent &event) override;
    void keyEvent(const InputMethodEntry &entry, KeyEvent &keyEvent) override;
    void reset(const InputMethodEntry &entry, InputContextEvent &event) override;
    void reloadConfig() override;

private:
    bool useDirectMode(InputContext *ic, VietRsEngine *engine) const;
    void updateDirect(InputContext *ic, VietRsState *state, std::string_view next_word);
    void setPreedit(InputContext *ic, VietRsEngine *engine, const char *text);
    void clearPreedit(InputContext *ic);
    void flushAndClear(InputContext *ic, VietRsState *state);

    Instance *instance_;
    FactoryFor<VietRsState> factory_;
};

class VietRsAddonFactory final : public AddonFactory {
public:
    AddonInstance *create(AddonManager *manager) override {
        return new VietRsEngineAddon(manager->instance());
    }
};

} // namespace fcitx

#endif // FCITX5_VIETRS_H
