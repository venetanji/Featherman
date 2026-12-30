#import <UIKit/UIKit.h>

// winit owns the window and its Metal view. Either UIKit or winit can
// finish starting first, and UIKit can reconnect the same game later.
static __weak UIWindowScene *gameScene;
static __weak UIWindow *gameWindow;

static void attachWindow(void) {
    UIWindowScene *scene = gameScene;
    UIWindow *window = gameWindow;
    if (!scene || !window) return;
    window.windowScene = scene;
    window.frame = scene.coordinateSpace.bounds;
    [window makeKeyAndVisible];
    [window layoutIfNeeded];
    if (window.windowScene == scene && !window.hidden) {
        fprintf(stderr, "Featherman window attached to UIKit scene\n");
    }
}

void featherman_attach_view(void *pointer) {
    UIView *view = (__bridge UIView *)pointer;
    gameWindow = view.window;
    attachWindow();
}

@interface FeathermanSceneDelegate : UIResponder <UIWindowSceneDelegate>
@end

@implementation FeathermanSceneDelegate
- (void)scene:(UIScene *)scene willConnectToSession:(UISceneSession *)session
      options:(UISceneConnectionOptions *)options {
    if (![scene isKindOfClass:UIWindowScene.class]) return;
    gameScene = (UIWindowScene *)scene;
    attachWindow();
}

- (void)sceneDidDisconnect:(UIScene *)scene {
    if (gameScene != scene) return;
    gameWindow.windowScene = nil;
    gameScene = nil;
}
@end

void featherman_open_privacy(void) {
    NSURL *url = [NSURL URLWithString:@"https://venetanji.github.io/Featherman/privacy/"];
    [[UIApplication sharedApplication] openURL:url options:@{} completionHandler:nil];
}

extern void featherman_main(void);

int main(void) {
    @autoreleasepool {
        featherman_main();
    }
    return 0;
}
