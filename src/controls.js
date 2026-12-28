// One set of menu actions for the exported Studio widgets, keyboard and gamepad.
var Controls = (function () {
    var keys = new Set(), pad = {}, previous = {}, selection = 0, lastMenu;
    var navigating = false, focus, note, status, arrow;
    var chapters = ["Tutorial", "Hatching", "Juvenile", "Aviator"];
    var directions = {ArrowUp:"up", ArrowDown:"down", ArrowRight:"right", ArrowLeft:"left",
        KeyW:"up", KeyS:"down", KeyA:"left", KeyD:"right", Space:"accept",
        Enter:"accept", Escape:"back", KeyP:"pause", KeyR:"restart"};

    function menu(scene) {
        var lobby = scene.lobby, ui = scene.uiLayer;
        if (lobby) {
            if (lobby.infoPage.visible) return [lobby.infoPage.getChildByName("people"), "back"];
            if (lobby.settingPop.visible) return settings(lobby.settingPop.getChildByName("Sprite_1"));
            if (lobby.levelSelect.visible) return [lobby.levelSelect.getChildByName("Sprite_1"),
                "hatching", "juvenile", "aviator", "close"];
            return [lobby._ccs.node, "tutorial", "arcade", "setting", "info"];
        }
        if (!ui) return null;
        if (ui.questWindow.open) return [ui.questWindow];
        if (ui.pauseLayer.rootNode.visible) return settings(ui.pauseLayer.rootNode.getChildByName("pause"), true);
        if (ui.revive.rootNode.visible) return [ui.revive.rootNode.getChildByName("revive"), "pay feather", "home"];
        if (ui.nofeathers.rootNode.visible) return [ui.nofeathers.rootNode.getChildByName("ohh"), "retry", "home"];
        if (ui.victory.rootNode.visible) return [ui.victory.rootNode.getChildByName("victory"), "go", "home"];
        if (ui.featherStore.rootNode.visible) return [ui.featherStore.rootNode.getChildByName("store"),
            "close", "feather1", "feather2", "feather3"];
        return null;
    }

    function settings(node, paused) {
        return [node].concat(paused ? ["play", "retry", "home"] : ["close"],
            FM.GUIDE ? "m-on" : "m-off", FM.SOUND ? "s-on" : "s-off");
    }

    function select(items) {
        if (lastMenu !== items[0]) {
            lastMenu = items[0];
            selection = 0;
        }
        return items[0].getChildByName(items[1 + selection]);
    }

    function press(action) {
        var scene = cc.director.getRunningScene();
        if (!scene) return;
        var ui = scene.uiLayer, items = menu(scene);
        navigating = true;
        if (items) {
            if (ui && ui.questWindow.open) {
                if (action === "accept" && ui.questWindow.nextListener.isEnabled()) ui.questWindow.next();
                return;
            }
            select(items);
            if (["up","down","left","right"].includes(action)) {
                var count = items.length - 1;
                selection = (selection + count + (action === "up" || action === "left" ? -1 : 1)) % count;
            } else if (action === "accept") {
                var widget = select(items);
                if (widget.isEnabled()) widget._pushDownEvent();
            } else if (action === "restart" && ui && ui.pauseLayer.rootNode.visible) {
                items[0].getChildByName("retry")._pushDownEvent();
            } else if (action === "back" || action === "pause") {
                var close = items.find(name => ["close", "back", "play"].includes(name));
                if (close) items[0].getChildByName(close)._pushDownEvent();
            }
            return;
        }
        if (!ui) return;
        if (action === "back" || action === "pause") {
            ui.hatchingUi.stopHatching();
            ui.pauseLayer.show();
        } else if (action === "accept") {
            if (ui.world.incubating) ui.hatchingUi.startHatching();
            else cc.eventManager.dispatchCustomEvent("flock_stop");
        }
    }

    function release(action) {
        var scene = cc.director.getRunningScene();
        if (action === "accept" && scene && scene.uiLayer && scene.gameLayer.incubating)
            scene.uiLayer.hatchingUi.stopHatching();
    }

    function poll() {
        var controller = Array.from(navigator.getGamepads ? navigator.getGamepads() : []).find(Boolean);
        var button = i => !!controller?.buttons[i]?.pressed;
        var x = controller?.axes[0] || 0, y = controller?.axes[1] || 0;
        pad = {left:button(14) || x < -0.55, right:button(15) || x > 0.55,
            up:button(12) || y < -0.55, down:button(13) || y > 0.55,
            accept:button(0), back:button(1), pause:button(9)};
        for (var action in pad) {
            if (pad[action] && !previous[action]) press(action);
            if (!pad[action] && previous[action]) release(action);
        }
        previous = pad;
        var held = k => keys.has(k) || button({up:12,down:13,left:14,right:15}[k]);
        var dx = held("right") - held("left"), dy = held("up") - held("down");
        if (!dx && !dy && Math.hypot(x,y) > 0.24) { dx = x; dy = -y; }
        return dx || dy ? cc.pNormalize(cc.p(dx, dy)) : null;
    }

    function nearest(points, pos) {
        var closest, distance = Infinity;
        for (var point of points) {
            var d = cc.pDistance(pos, point);
            if (d < distance) { closest = point; distance = d; }
        }
        return closest;
    }

    function route(scene) {
        var world = scene.gameLayer, bird = world.bird, script = scene.script;
        if (world.incubating) return ["Hold the egg or A / Space to hatch"];
        if (bird.isConfused()) return ["Caught in a hazard · regain your bearings"];
        if (bird.inWinter) return ["Freezing! Fly south", world.storeTarget];
        if (bird.modifiers && Object.keys(bird.modifiers).length) return ["Rain slows the flock · steer clear"];
        if (FM.STAMINA < FM.MAXSTAMINA * 0.25 && !bird.currentArea("cliff"))
            return [bird.isLanded() && bird.currentArea() ? "Rest here to recharge" : "Low energy · land on an island"];
        var lesson = script.nextTutArea;
        if (lesson === "rescue") return ["Fly to the stranded bird", script.rescue.body.p];
        if (/^tut[1-4]$/.test(lesson)) {
            var area = script.areas.find(a => a.name === lesson);
            return [bird.currentAreas[lesson] ? "Land here · Tap or A / Space" : "Follow Featherman", area.centroid];
        }
        if (FM.FLOCK >= FM.CURRENT_CHAPTER.FLOCK_GOAL || FM.HATCHED ||
            (lesson === "store" && !bird.hasVisitedStore)) {
            if (bird.currentArea("store") && bird.isLanded()) return ["Rest here until spring"];
            return ["Land at the winter store", world.storeTarget];
        }
        if (FM.STICKS >= FM.STICKS_FOR_NEST) {
            return [bird.currentArea("cliff") ? "Land here to build your nest" : "Land on a cliff",
                nearest(world.cliffs, bird.body.p)];
        }
        var sticks = world.collectibles.filter(item => item instanceof Stick && !item.collided);
        return ["Fly north · Sticks " + FM.STICKS + " / " + FM.STICKS_FOR_NEST, nearest(sticks, bird.body.p)];
    }

    function show(text, details, angle) {
        note.hidden = !text;
        if (!text) return;
        if (note.firstElementChild.textContent !== text) note.firstElementChild.textContent = text;
        if (status.textContent !== details) status.textContent = details || "";
        arrow.hidden = angle == null;
        if (!arrow.hidden) arrow.style.transform = "rotate(" + angle + "rad)";
    }

    var keyboardFlying = false;
    function frame() {
        var input = poll();
        var scene = cc.director.getRunningScene(), items = scene && menu(scene);
        var ui = scene && scene.uiLayer;
        focus.hidden = true;
        if (items) {
            if (ui && ui.questWindow.open) {
                show("Tap or press A / Enter", "Featherman  ·  " + ui.questWindow.currentStep + " / " + ui.questWindow.lastStep);
            } else {
                var target = select(items);
                if (navigating && target) {
                    var rect = target.getBoundingBox();
                    var center = target.getParent().convertToWorldSpace(cc.p(rect.x + rect.width/2, rect.y + rect.height/2));
                    focus.hidden = false;
                    focus.style.left = center.x / 8 + "%";
                    focus.style.top = (100 - center.y / 12.8) + "%";
                    focus.style.width = (rect.width + 12) / 8 + "%";
                    focus.style.height = (rect.height + 12) / 12.8 + "%";
                }
                if (scene.lobby && scene.lobby.levelSelect.visible) {
                    var choice = FM.CHAPTERS[1 + selection];
                    show(choice && navigating ? chapters[selection+1] + " · Grow to " + choice.FLOCK_GOAL + " birds" :
                        "Hatching 10  ·  Juvenile 15  ·  Aviator 20", "Hatch in the north and return to the store");
                } else if (ui && ui.victory.rootNode.visible) {
                    show(chapters[FM.CURRENT_CHAPTER.N - 1] + " complete · " + Math.floor(FM.SCORE) + " points",
                        FM.CURRENT_CHAPTER.N === 4 ? "Play again or return home" : "Continue to " + chapters[FM.CURRENT_CHAPTER.N]);
                } else if (ui && ui.featherStore.rootNode.visible) {
                    show("Winter store · " + FM.COINS + (FM.COINS === 1 ? " coin" : " coins"), "1 feather for 10  ·  3 for 25  ·  5 for 40");
                } else if (ui && ui.pauseLayer.rootNode.visible) {
                    show("Slide and hold to fly · Tap to land", "Move with arrows or stick · A / Space to land or hatch");
                } else if (ui && ui.revive.rootNode.visible) {
                    show("Out of energy", "Use one feather to refill · " + FM.FEATHER_COUNT + " left");
                } else if (ui && ui.nofeathers.rootNode.visible) {
                    show("Migration ended · " + Math.floor(FM.SCORE) + " points", "Try again or return home");
                } else show("");
            }
        } else if (ui && scene.script) {
            if (!ui.world.incubating && !FM.GAME_PAUSED && (input || keyboardFlying))
                FM.VELOCITY = input || cc.p(0,0);
            keyboardFlying = !!input;
            var [text, point] = route(scene);
            var pos = ui.world.bird.body.p;
            var angle = FM.GUIDE && point && cc.pDistance(pos, point) > 50 ?
                Math.atan2(point.x - pos.x, point.y - pos.y) : null;
            var season = FM.SEASON ? "Spring" : "Winter";
            show(text, season + "   ·   Flock " + FM.FLOCK + " / " + FM.CURRENT_CHAPTER.FLOCK_GOAL +
                "   ·   " + Math.floor(FM.SCORE) + " pts", angle);
        } else show("");
    }

    function init() {
        focus = document.querySelector("#focus");
        note = document.querySelector("#note");
        status = document.querySelector("#status");
        arrow = document.querySelector("#arrow");
        window.addEventListener("keydown", function (event) {
            var action = directions[event.code];
            if (!action || event.altKey || event.ctrlKey || event.metaKey) return;
            event.preventDefault();
            if (event.repeat) return;
            keys.add(action);
            press(action);
        }, true);
        window.addEventListener("keyup", function (event) {
            var action = directions[event.code];
            keys.delete(action);
            release(action);
        }, true);
        window.addEventListener("pointerdown", () => { navigating = false; }, true);
        window.addEventListener("blur", function () {
            keys.clear();
            var scene = cc.director.getRunningScene();
            if (scene && scene.uiLayer && !FM.GAME_PAUSED) press("pause");
        });
        cc.director.getScheduler().scheduleUpdate({update:frame, __instanceId:ClassManager.getNewInstanceId()}, -1, false);
    }
    return {init:init};
})();
