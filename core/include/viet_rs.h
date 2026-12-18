#ifndef VIET_RS_H
#define VIET_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct VietRsEngine VietRsEngine;

typedef enum VietRsAction {
    VIET_RS_PASS_THROUGH = 0,
    VIET_RS_UPDATE_PREEDIT = 1,
    VIET_RS_COMMIT = 2,
} VietRsAction;

VietRsEngine *viet_rs_engine_new(void);
void viet_rs_engine_free(VietRsEngine *ptr);
void viet_rs_engine_reload_config(VietRsEngine *ptr);
bool viet_rs_engine_is_auto_english_app(VietRsEngine *ptr, const char *program);
bool viet_rs_engine_preedit_underline(VietRsEngine *ptr);
VietRsAction viet_rs_engine_process_char(
    VietRsEngine *ptr,
    uint32_t unicode_char,
    char *out_buf,
    size_t out_cap
);
bool viet_rs_engine_backspace(
    VietRsEngine *ptr,
    char *out_buf,
    size_t out_cap
);
size_t viet_rs_engine_flush(
    VietRsEngine *ptr,
    char *out_buf,
    size_t out_cap
);
void viet_rs_engine_reset(VietRsEngine *ptr);
bool viet_rs_engine_is_empty(const VietRsEngine *ptr);

#ifdef __cplusplus
}
#endif

#endif // VIET_RS_H
