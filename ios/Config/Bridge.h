// The C ABI between the Swift host and the Rust app (crates/split-app).
// Everything here is called on the main thread.
#ifndef GVS_BRIDGE_H
#define GVS_BRIDGE_H
#include <stdbool.h>

// An owned (+1 retained) RuneView (UIView *). Hand it to ARC with
// Unmanaged<UIView>.fromOpaque(ptr).takeRetainedValue().
void *gvs_create_view(void);

// Rust rings this when it has queued effects for the host.
void gvs_set_doorbell(void (*ring)(void));
// Queued effects as a JSON array; free with gvs_free_string.
char *gvs_take_effects(void);
// Post one HostEvent as JSON; false if it did not parse.
bool gvs_post_event(const char *json);
void gvs_free_string(char *s);
// The agent door: run one split_core::Request (JSON) against the saved
// training log, e.g. {"cmd":"log_set"}. Returns {"ok": …} or {"error": code,
// "message": text}; free with gvs_free_string. Any thread.
char *gvs_agent(const char *json);

// From Rune's iOS view (rune::ios): schedule a frame so poll() drains events.
void rune_ios_view_wake(void *view);
void rune_ios_view_pause(void *view);
void rune_ios_view_resume(void *view);

#endif
