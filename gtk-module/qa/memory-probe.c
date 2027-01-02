/* Optional glibc probe for the synthetic GTK test executable.
 * Report all arenas at the existing smaps_rollup sampling points.
 */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <fcntl.h>
#include <malloc.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int open64(const char *path, int flags, ...) {
    int (*next)(const char *, int, ...) = dlsym(RTLD_NEXT, "open64");
    if (strcmp(path, "/proc/self/smaps_rollup") == 0) {
        char *xml = NULL;
        size_t length = 0;
        FILE *stream = open_memstream(&xml, &length);
        if (stream) {
            int ok = malloc_info(0, stream);
            fclose(stream);
            if (ok == 0)
                fprintf(stderr, "ALLOCATOR-BEGIN\n%sALLOCATOR-END\n", xml);
            free(xml);
        }
    }
    if ((flags & O_CREAT) || ((flags & O_TMPFILE) == O_TMPFILE)) {
        va_list args;
        va_start(args, flags);
        int mode = va_arg(args, int);
        va_end(args);
        return next(path, flags, mode);
    }
    return next(path, flags);
}
