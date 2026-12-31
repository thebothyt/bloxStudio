#import <Foundation/Foundation.h>

extern void bloxstudio_ios_init_bridge(void);
extern int bloxstudio_ios_main(void);

int main(int argc, char *argv[]) {
    (void)argc;
    (void)argv;
    @autoreleasepool {
        bloxstudio_ios_init_bridge();
        // winit 0.30 invokes UIApplicationMain inside EventLoop::run_app.
        return bloxstudio_ios_main();
    }
}
