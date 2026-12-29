/* Loaded in the user flows' processes (scripts/flows.py): their data is thrown away, so it
 * need not reach the disk itself. Twelve apps asking the drive for that at once wait for
 * each other longer than they play. */
#include <fcntl.h>
#include <stdarg.h>
#include <unistd.h>

#ifdef __APPLE__
static int flows_fcntl(int fd, int command, ...) {
    va_list rest;
    va_start(rest, command);
    void *with = va_arg(rest, void *);
    va_end(rest);
    if (command == F_FULLFSYNC || command == F_BARRIERFSYNC) return 0;
    return fcntl(fd, command, with);
}
static int flows_fsync(int fd) { (void)fd; return 0; }
__attribute__((used, section("__DATA,__interpose"))) static const struct {
    const void *with, *in_place_of;
} swaps[] = {
    {(const void *)flows_fcntl, (const void *)fcntl},
    {(const void *)flows_fsync, (const void *)fsync},
};
#else
int fsync(int fd) { (void)fd; return 0; }
int fdatasync(int fd) { (void)fd; return 0; }
#endif
