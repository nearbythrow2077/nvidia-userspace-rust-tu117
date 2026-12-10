/* Owned-child synthetic utilization replies, never sent to the kernel. */
#define _GNU_SOURCE
#include <stdint.h>
#include <stdarg.h>
#include <string.h>
#include <sys/syscall.h>
#include <unistd.h>
#include <time.h>
struct control { uint32_t client, object, command, flags; uint64_t params; uint32_t size, status; };
_Static_assert(sizeof(struct control) == 32, "RM control ABI");
static uint32_t active, raw, gpu, memory, count, mask, calls, bad, fail_count;
static uint64_t virtual_ns;
static uint32_t domain_active, support, fail_domain, domain_raw, support_calls, domain_calls, rate_count;
static uint32_t domain_inputs[16], rate_masks[2];
void nvrs_util_domains(uint32_t enabled, uint32_t supported, uint32_t failing, uint32_t status) {
    domain_active=enabled; support=supported; fail_domain=failing; domain_raw=status;
    support_calls=0; domain_calls=0; rate_count=0;
    memset(domain_inputs,0,sizeof(domain_inputs)); memset(rate_masks,0,sizeof(rate_masks));
}
uint32_t nvrs_util_domain_observation(uint32_t index) {
    if (index==0) return support_calls;
    if (index==1) return domain_calls;
    if (index==2) return rate_count;
    if (index<5) return rate_masks[index-3];
    return index<21 ? domain_inputs[index-5] : 0;
}
void nvrs_util_reply(uint32_t enabled, uint32_t status, uint32_t g, uint32_t m,
                     uint32_t n, uint32_t returned_mask, uint32_t failures) {
    active=enabled; raw=status; gpu=g; memory=m; count=n; mask=returned_mask;
    fail_count=failures; calls=0; bad=0; virtual_ns=0;
}
uint32_t nvrs_util_calls(void) { return calls; }
uint32_t nvrs_util_bad(void) { return bad; }
uint64_t nvrs_util_virtual_ns(void) { return virtual_ns; }
time_t time(time_t *out) {
    time_t value=active ? (time_t)(virtual_ns/1000000000ULL) : (time_t)syscall(SYS_time, NULL);
    if (out) *out=value;
    return value;
}
int nanosleep(const struct timespec *req, struct timespec *rem) {
    if (!active) return (int)syscall(SYS_nanosleep, req, rem);
    virtual_ns+=(uint64_t)req->tv_sec*1000000000ULL+(uint64_t)req->tv_nsec;
    if (rem) memset(rem,0,sizeof(*rem));
    return 0;
}
int ioctl(int fd, unsigned long request, ...) {
    va_list args; va_start(args,request); void *arg=va_arg(args,void *); va_end(args);
    if (active && request==0xc020462aUL && arg) {
        struct control *c=arg;
        if (domain_active && c->command==0x20809009 && c->size==8 && c->params) {
            uint32_t *p=(void *)(uintptr_t)c->params;
            if (!support_calls && (p[0] || p[1] || c->flags)) ++bad;
            ++support_calls; p[1]=support;
            c->status=fail_domain==0 ? domain_raw : 0;
            return 0;
        }
        if (domain_active && c->command==0x20809064 && c->size==520 && c->params) {
            uint32_t *p=(void *)(uintptr_t)c->params;
            uint32_t api=p[2], expected[130]={0}; expected[1]=1; expected[2]=api;
            if (memcmp(p,expected,sizeof(expected)) || c->flags) ++bad;
            if (domain_calls<16) domain_inputs[domain_calls]=api;
            ++domain_calls; p[3]=api==1 ? 1 : api==2 ? 4 : api==4 ? 16 : 32;
            p[5]=0xffffffff; /* Utilization must ignore clock percentage scaling. */
            c->status=api==fail_domain ? domain_raw : 0;
            return 0;
        }
        if (c->command==0x2080a097 && c->size==1168 && c->params) {
            uint32_t *p=(void *)(uintptr_t)c->params;
            if (!calls) {
                uint32_t expected[292]={0};
                expected[0]=domain_active ? p[0] : 2; expected[1]=1;
                expected[5]=expected[0]==2 ? 16 : 0;
                rate_count=p[0]; rate_masks[0]=p[1]; rate_masks[1]=p[5];
                if (memcmp(p,expected,sizeof(expected)) || c->flags) ++bad;
            }
            ++calls;
            p[0]=count; p[1]=mask; p[5]=mask; p[2]=gpu; p[6]=memory;
            c->status=calls<=fail_count ? raw : 0;
            return 0;
        }
    }
    return (int)syscall(SYS_ioctl,fd,request,arg);
}
