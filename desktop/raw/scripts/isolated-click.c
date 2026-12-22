/* Test-only Wayland pointer, never part of the product. Invoke only with the
 * isolated smoke script's private compositor and its fixed 1280x900 output. */
#define _POSIX_C_SOURCE 200809L
#include <assert.h>
#include <linux/input-event-codes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <wayland-client.h>
#include "pointer.h"

static struct zwlr_virtual_pointer_manager_v1 *manager;
static struct wl_seat *seat;
static void global(void *data, struct wl_registry *registry, uint32_t name,
                   const char *interface, uint32_t version) {
    (void)data; (void)version;
    if (!strcmp(interface, "zwlr_virtual_pointer_manager_v1"))
        manager=wl_registry_bind(registry,name,&zwlr_virtual_pointer_manager_v1_interface,1);
    if (!strcmp(interface, "wl_seat") && !seat)
        seat=wl_registry_bind(registry,name,&wl_seat_interface,1);
}
static void remove_global(void *data, struct wl_registry *registry,uint32_t name){
    (void)data; (void)registry; (void)name;
}
static const struct wl_registry_listener listener={global,remove_global};
static void wait_ms(long ms) {
    struct timespec delay={ms/1000,(ms%1000)*1000000};
    nanosleep(&delay,NULL);
}
int main(int argc, char **argv) {
    const char *runtime=getenv("XDG_RUNTIME_DIR"), *display=getenv("WAYLAND_DISPLAY");
    if (argc!=3 || !runtime || strncmp(runtime,"/tmp/formwright-native-smoke.",29)
        || !display || strncmp(display,"wayland-",8) || strchr(display,'/')) {
        fputs("Refusing to access a non-test compositor\n",stderr); return 1;
    }
    char *end;
    unsigned long x=strtoul(argv[1],&end,10); if (*end || x>=1280) return 2;
    unsigned long y=strtoul(argv[2],&end,10); if (*end || y>=900) return 2;
    struct wl_display *d=wl_display_connect(NULL);
    assert(d);
    struct wl_registry *r=wl_display_get_registry(d);
    wl_registry_add_listener(r,&listener,NULL);
    assert(wl_display_roundtrip(d)>=0 && manager && seat);
    struct zwlr_virtual_pointer_v1 *p=zwlr_virtual_pointer_manager_v1_create_virtual_pointer(manager,seat);
    assert(wl_display_roundtrip(d)>=0);
    wait_ms(300);
    zwlr_virtual_pointer_v1_motion_absolute(p,1,(uint32_t)x,(uint32_t)y,1280,900);
    zwlr_virtual_pointer_v1_frame(p);
    assert(wl_display_roundtrip(d)>=0);
    wait_ms(250);
    zwlr_virtual_pointer_v1_button(p,251,BTN_LEFT,WL_POINTER_BUTTON_STATE_PRESSED);
    zwlr_virtual_pointer_v1_frame(p);
    assert(wl_display_roundtrip(d)>=0);
    wait_ms(125);
    zwlr_virtual_pointer_v1_button(p,376,BTN_LEFT,WL_POINTER_BUTTON_STATE_RELEASED);
    zwlr_virtual_pointer_v1_frame(p);
    assert(wl_display_roundtrip(d)>=0);
    wait_ms(150);
    zwlr_virtual_pointer_v1_destroy(p);
    zwlr_virtual_pointer_manager_v1_destroy(manager);
    wl_seat_destroy(seat); wl_registry_destroy(r);
    wl_display_disconnect(d);
    return 0;
}
