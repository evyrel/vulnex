#import <Cocoa/Cocoa.h>
#import <WebKit/WebKit.h>

static WKWebView *findWebView(NSView *v) {
    if ([v isKindOfClass:WKWebView.class]) return (WKWebView *)v;
    for (NSView *child in v.subviews) {
        WKWebView *found = findWebView(child);
        if (found) return found;
    }
    return nil;
}
static void fail(const char *step) {
    fprintf(stderr, "Failed at %s\n", step);
    exit(1);
}
static void later(dispatch_block_t block) {
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 300 * NSEC_PER_MSEC), dispatch_get_main_queue(), block);
}
static void runStep(void);
static NSUInteger step;
static void advance(void) {
    fprintf(stderr, "Passed step %lu\n", (unsigned long)step++);
    later(^{ runStep(); });
}
static void capture(WKWebView *web, NSString *name) {
    [web takeSnapshotWithConfiguration:nil completionHandler:^(NSImage *image, NSError *error) {
        if (error || !image) fail("WebKit snapshot");
        NSBitmapImageRep *rep = [NSBitmapImageRep imageRepWithData:image.TIFFRepresentation];
        NSData *png = [rep representationUsingType:NSBitmapImageFileTypePNG properties:@{}];
        NSString *dir = NSProcessInfo.processInfo.environment[@"VNX_SHOTS"];
        if (![png writeToFile:[dir stringByAppendingPathComponent:name] atomically:YES]) fail("PNG");
        advance();
    }];
}
static void runStep(void) {
    WKWebView *web=nil;
    for (NSWindow *window in NSApp.windows) {
        if (window.visible && [window isKindOfClass:NSOpenPanel.class]) {
            NSOpenPanel *panel = (NSOpenPanel *)window;
            if (step != 6 && step != 7) fail("unexpected picker");
            NSString *fixture = NSProcessInfo.processInfo.environment[@"VNX_FIXTURE"];
            if (![panel.directoryURL.path.stringByResolvingSymlinksInPath isEqual:fixture.stringByResolvingSymlinksInPath]) {
                panel.directoryURL=[NSURL fileURLWithPath:fixture isDirectory:YES];
                later(^{ runStep(); });
                return;
            }
            static NSUInteger polls;
            if (++polls % 5 != 0) {later(^{ runStep(); });return;}
            fprintf(stderr,"Confirming synthetic directory\n");
            if (polls % 10 == 0) {
                NSEvent *enter = [NSEvent keyEventWithType:NSEventTypeKeyDown location:NSZeroPoint modifierFlags:0 timestamp:NSProcessInfo.processInfo.systemUptime windowNumber:panel.windowNumber context:nil characters:@"\r" charactersIgnoringModifiers:@"\r" isARepeat:NO keyCode:36];
                [panel sendEvent:enter];
            } else {
                [panel performSelector:@selector(ok:) withObject:nil afterDelay:0.1 inModes:@[NSDefaultRunLoopMode,NSModalPanelRunLoopMode]];
            }
            if (step == 6) advance(); else later(^{runStep();});
            return;
        }
        if (window.visible && !web) web=findWebView(window.contentView);
    }
    if (!web || step==6) {later(^{runStep();});return;}
    NSDictionary *shots=@{@2:@"welcome.png",@4:@"home.png",@8:@"audit.png",@11:@"dark-theme.png",@15:@"report.png",@18:@"history.png",@21:@"analytics.png",@23:@"settings.png",@25:@"light-theme.png"};
    if (shots[@(step)]) {capture(web,shots[@(step)]);return;}
    if (step==26) {
        [web.window setContentSize:NSMakeSize(780,600)];
        advance();
        return;
    }
    NSArray *actions=@[
        @"click('English')", @"click('Dark')", @"", @"click('Continue')", @"",
        @"click('Add your project here')", @"", @"document.querySelector('.home .primary:enabled')", @"",
        @"click('Start audit',true)", @"has('Open report')", @"", @"click('Open report')",
        @"has('RUSTSEC-2024-0421') && has('Edges') && click('Discarded parse result',true)",
        @"has('RS-PARSE-DISCARD@1') && document.querySelector('details summary')?.click()===undefined", @"",
        @"click('History')", @"has('Open report')", @"", @"click('Analytics')", @"has('Files with findings')", @"",
        @"click('Settings')", @"", @"click('Light')", @"", @"",
        @"innerWidth < 890 && click('History')", @"click('Open report')", @"has('RUSTSEC-2024-0421') && click('Settings')",
        @"click('Clear history')", @"click('Delete')", @"click('History')", @"has('No saved reports') && !document.querySelector('[role=alert]')"
    ];
    if(step==actions.count){fprintf(stderr,"PASS native review and history\n");exit(0);}
    NSString *expr=[NSString stringWithFormat:@"(()=>{const has=t=>document.body.innerText.includes(t);const click=(t,prefix=false)=>{const b=[...document.querySelectorAll('button:enabled')].find(b=>prefix?b.textContent.trim().startsWith(t):b.textContent.trim()===t);if(!b)return false;setTimeout(()=>b.click(),0);return true};return Boolean(%@)})()",actions[step]];
    [web evaluateJavaScript:expr completionHandler:^(id value,NSError *error){
        if(error) fail("WebKit evaluation");
        if (![value boolValue]) {
            static NSUInteger misses;
            if (++misses % 15 == 0) {
                [web evaluateJavaScript:@"JSON.stringify({alert:!!document.querySelector('[role=alert]'),busy:!!document.querySelector('progress'),home:!!document.querySelector('.home'),folder:!!document.querySelector('.home article'),ready:!!document.querySelector('.home .primary:enabled')})" completionHandler:^(id state,NSError *ignored){NSLog(@"Waiting at %lu %@",(unsigned long)step,state);}];
            }
            later(^{runStep();});return;
        }
        if(step==5){
            later(^{
                [web evaluateJavaScript:@"[...document.querySelectorAll('button')].find(b=>b.innerText.trim()==='Folder').click()" completionHandler:^(id response,NSError *failure){if(failure) fail("folder action");}];
                advance();
            });
        } else advance();
    }];
}
__attribute__((constructor)) static void setup(void) {
    dispatch_async(dispatch_get_main_queue(), ^{
        dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 180*NSEC_PER_SEC), dispatch_get_main_queue(), ^{
            fprintf(stderr,"Timed out at step %lu\n",(unsigned long)step);exit(2);
        });
        runStep();
    });
}
