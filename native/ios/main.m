#import <UIKit/UIKit.h>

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
