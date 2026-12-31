#import <Foundation/Foundation.h>

extern void studbench_ios_init_bridge(void);
extern int studbench_ios_main(void);

int main(int argc, char *argv[]) {
    (void)argc;
    (void)argv;
    @autoreleasepool {
        studbench_ios_init_bridge();
        // winit 0.30 invokes UIApplicationMain inside EventLoop::run_app.
        return studbench_ios_main();
    }
}
