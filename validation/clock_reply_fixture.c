/* Owned-child synthetic replies only; never preload globally. No fixture reply
 * is sent to the kernel. Non-clock operations retain actual driver behavior. */
#define _GNU_SOURCE
#include <stdint.h>
#include <stdarg.h>
#include <sys/syscall.h>
#include <unistd.h>
#include <time.h>
struct control { uint32_t client, object, command, flags; uint64_t params; uint32_t size, status; };
_Static_assert(sizeof(struct control) == 32, "RM control ABI");
static uint32_t active, supported, scale, frequency, target, status, fail_count;
static uint32_t calls[3], bad, inputs[16];
static uint64_t virtual_ns;
void nvrs_clock_arm(uint32_t enabled, uint32_t support, uint32_t percent,
                    uint32_t khz, uint32_t command_index, uint32_t raw, uint32_t failures) {
    active = enabled; supported = support; scale = percent; frequency = khz;
    target = command_index; status = raw; fail_count = failures;
    for (int i=0;i<3;++i) calls[i]=0;
    for (int i=0;i<16;++i) inputs[i]=0;
    bad=0; virtual_ns=0;
}
uint32_t nvrs_clock_calls(uint32_t i) { return i<3 ? calls[i] : 0; }
uint32_t nvrs_clock_input(uint32_t i) { return i<16 ? inputs[i] : 0; }
uint32_t nvrs_clock_bad(void) { return bad; }
uint64_t nvrs_clock_ns(void) { return virtual_ns; }
time_t time(time_t *out) {
    time_t value = active ? (time_t)(virtual_ns / 1000000000ULL) : (time_t)syscall(SYS_time, NULL);
    if(out) *out=value;
    return value;
}
int nanosleep(const struct timespec *req, struct timespec *rem) {
    if(!active) return (int)syscall(SYS_nanosleep, req, rem);
    virtual_ns+=(uint64_t)req->tv_sec*1000000000ULL+(uint64_t)req->tv_nsec;
    if(rem) { rem->tv_sec=0;rem->tv_nsec=0; }
    return 0;
}
int ioctl(int fd, unsigned long request, ...) {
    va_list args;va_start(args,request);void *arg=va_arg(args,void *);va_end(args);
    if(active && request==0xc020462aUL && arg) {
        struct control *c=arg;
        int index=c->command==0x20809009 ? 0 : c->command==0x20809064 ? 1 : c->command==0x20809004 ? 2 : -1;
        if(index>=0 && c->params) {
            uint32_t *p=(void *)(uintptr_t)c->params;
            uint32_t size=index==0 ? 8 : index==1 ? 520 : 1544;
            if(c->size!=size || c->flags!=0) { ++bad;c->status=31;return 0; }
            if(p[0] || (index && p[1]!=1)) ++bad;
            if(index==0) { p[1]=supported; }
            if(index==1) {
                if(calls[1]<16) inputs[calls[1]]=p[2];
                if(p[2]!=1 && p[2]!=2 && p[2]!=4 && p[2]!=8) ++bad;
                p[3]=p[2]<<9;p[4]=1;p[5]=scale;
            }
            if(index==2) {
                if(p[2] || p[3]==0 || p[6]) ++bad;
                p[4]=frequency;p[5]=0xabcdef01;p[7]=0x12345678;
            }
            ++calls[index];
            c->status=((uint32_t)index==target && calls[index]<=fail_count) ? status : 0;
            return 0;
        }
    }
    return (int)syscall(SYS_ioctl,fd,request,arg);
}
