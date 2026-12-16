/* Optional Xvfb fixture input. Run only on a dedicated test X server. */
#include <X11/Xlib.h>
#include <X11/extensions/XTest.h>
#include <X11/keysym.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>

int main(int argc, char **argv)
{
    if (argc < 2)
        return 2;

    Display *display = XOpenDisplay(NULL);
    if (!display)
        return 1;

    bool ok = false;
    if (strcmp(argv[1], "move") == 0 && argc == 4) {
        Window window, ignored;
        int revert, x, y;
        XGetInputFocus(display, &window, &revert);
        if (window != None && window != PointerRoot &&
            XTranslateCoordinates(display, window, DefaultRootWindow(display),
                                  atoi(argv[2]), atoi(argv[3]), &x, &y, &ignored))
            ok = XTestFakeMotionEvent(display, DefaultScreen(display), x, y, CurrentTime);
    } else if (argc == 2 && strcmp(argv[1], "leave") == 0) {
        ok = XTestFakeMotionEvent(display, DefaultScreen(display), 0, 0, CurrentTime);
    } else if (argc == 2 && (strcmp(argv[1], "down") == 0 || strcmp(argv[1], "shift-down") == 0)) {
        const bool shifted = strcmp(argv[1], "shift-down") == 0;
        KeyCode shift = XKeysymToKeycode(display, XK_Shift_L);
        if (shifted)
            XTestFakeKeyEvent(display, shift, True, CurrentTime);
        ok = XTestFakeButtonEvent(display, 5, True, CurrentTime);
        XTestFakeButtonEvent(display, 5, False, CurrentTime);
        if (shifted)
            XTestFakeKeyEvent(display, shift, False, CurrentTime);
    }
    XSync(display, False);
    XCloseDisplay(display);
    return ok ? 0 : 1;
}
