/* Test-only, explicitly armed synthetic syscall failures in an owned child. */
#define _GNU_SOURCE
#include <errno.h>
#include <stdint.h>
#include <stdarg.h>
#include <sys/syscall.h>
#include <unistd.h>
struct control { uint32_t client, object, command, flags; uint64_t params; uint32_t size, status; };
static uint32_t armed, errors, calls;
static int error_number;
void nvrs_errno_configure(uint32_t active, int number, uint32_t count) {
    armed = active; error_number = number; errors = count; calls = 0;
}
uint32_t nvrs_errno_calls(void) { return calls; }
int ioctl(int fd, unsigned long request, ...) {
    va_list args; va_start(args, request); void *argument = va_arg(args, void *); va_end(args);
    if (armed && request == 0xc020462aUL && argument) {
        struct control *control = argument;
        if (control->command == 0x20802068 && control->size == 4 && control->params) {
            ++calls;
            if (calls <= errors) { errno = error_number; return -1; }
            *(uint32_t *)(uintptr_t)control->params = 256;
            control->status = 0;
            return 0;
        }
    }
    return (int)syscall(SYS_ioctl, fd, request, argument);
}
