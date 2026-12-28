var Hatching = cc.Layer.extend({
	ctor: function (world) {
		this._super();
		this.world = world;
		this._ccs = ccs.load(res.Nest_json);
		this.hatchingUi = this._ccs.node;
		this.timeline = this._ccs.action;
		this.timeline.gotoFrameAndPause(0);
		this.hatchingUi.runAction(this.timeline);
		this.hatchingUi.setPosition(cc.visibleRect.center.x,450);
		this.hatchingUi.setVisible(false);
		this.hatchingUi.setScale(0.8);
		this.addChild(this.hatchingUi, 8000);
		for (i = 1; i <= FM.CURRENT_CHAPTER.EGGS_PER_BATCH; i++) {
			this.hatchingUi.getChildByName("egg"+i).setVisible(true);
		}

		this.hatchListener = cc.EventListener.create({
			event: cc.EventListener.TOUCH_ONE_BY_ONE,
			swallowTouches: true,
			onTouchBegan: function (touch, event) {
				if (FM.GAME_PAUSED) return false;
				var target = event.getCurrentTarget();
				//Get the position of the current point relative to the button
				var locationInNode = target.convertToNodeSpace(touch.getLocation());    
				var rect = cc.rect(-300, -300, 600, 600);
				if (cc.rectContainsPoint(rect, locationInNode)) {
					target.getParent().startHatching();
					return true;
				}
				return false;
			},
			onTouchCancelled: this.stopHatching.bind(this),
			onTouchEnded: function (touches, event) {
				if (FM.GAME_PAUSED) return false;
				var target = event.getCurrentTarget();
				target.getParent().stopHatching();
				return true;
			}
		});
		this.hatchListener.setEnabled(false);

		cc.eventManager.addListener(this.hatchListener, this.hatchingUi);
		this.hide();
	},

	startHatching: function () {
		if (!this.hatchingUi.isVisible() || FM.GAME_PAUSED) return;
		var frame = this.timeline.getCurrentFrame() || 0;
		this.timeline.gotoFrameAndPlay(0,85,frame,false);
		this.timeline.setLastFrameCallFunc(function () {
			this.successfulHatch();
		}.bind(this))
	},

	successfulHatch: function () {
		this.timeline.clearLastFrameCallFunc();
		this.hide();
		FM.HATCHED = true;
		FM.STICKS -= FM.STICKS_FOR_NEST;
		cc.eventManager.dispatchCustomEvent('successful_hatch');
		if (FM.SOUND) {cc.audioEngine.playEffect(res.Babybird_mp3, false)}
	},
	
	stopHatching: function () {
		this.timeline.pause();
	},

	show: function () {

		this.world.incubating = true;
		this.world.freeze(FM.GAME_PAUSED);
		this.hatchListener.setEnabled(true);
		this.hatchingUi.setVisible(true);
		this.resume();
		this.hatchingUi.resume();
	},
	
	hide: function () {
		this.world.incubating = false;
		if (this.hatchingUi.isVisible()) this.world.freeze(false);
		this.timeline.gotoFrameAndPause(0);
		this.hatchListener.setEnabled(false);
		this.hatchingUi.setVisible(false);
		this.pause();
		this.hatchingUi.pause();
	}
});

var Revive = cc.Layer.extend({
	ctor: function (world) {
		this._super();
		this.world = world;
		this._ccs = ccs.load(res.ReviveMenu_json);
		this.rootNode = this._ccs.node;
		this.timeline = this._ccs.action;
		this.rootNode.runAction(this.timeline);
		this.timeline.gotoFrameAndPause(0);
		this.setPosition(cc.visibleRect.center);
		this.addChild(this.rootNode, 6500);
		this.rootNode.setVisible(false);
		
		this.rootNode.getChildByName("revive").getChildByName("home").addTouchEventListener(function (button,event) {
			if (event == 0) {
				var next = new LobbyScene();
				var transition = new cc.TransitionFade(0.2, next , cc.color(255, 255, 255, 255));
				cc.director.runScene(transition);
				return true;
			}

		}, this);
		
		this.rootNode.getChildByName("revive").getChildByName("pay feather").addTouchEventListener(function (button,event) {
			if (event == 0 && FM.FEATHER_COUNT > 0) {
				this.world.bird.useFeather();
				this.rootNode.runAction(cc.sequence(cc.fadeOut(0.3),cc.callFunc(function () {
					this.rootNode.setVisible(false);
				}, this)));
				this.world.freeze(false);
				return true;
			}

		}, this);
	},

	show: function () {
		this.world.freeze(true);
		if (FM.SOUND) {cc.audioEngine.playEffect(res.Continue_mp3, false);}
		this.rootNode.setVisible(true);
		this.rootNode.setOpacity(255);
		this.timeline.play('open', false);
	}
	
});

var NoFeathers = cc.Layer.extend({
	ctor: function (world, ui) {
		this.ui = ui;
		this._super();
		this.world = world;
		this._ccs = ccs.load(res.NoFeathers_json);
		this.rootNode = this._ccs.node;
		this.timeline = this._ccs.action;
		this.rootNode.runAction(this.timeline);
		this.timeline.gotoFrameAndPause(0);
		this.setPosition(cc.visibleRect.center);
		this.addChild(this.rootNode, 6500);
		this.rootNode.setVisible(false);

		this.rootNode.getChildByName("ohh").getChildByName("home").addTouchEventListener(function (button,event) {
			if (event == 0) {
				var next = new LobbyScene();
				var transition = new cc.TransitionFade(0.2, next , cc.color(255, 255, 255, 255));
				cc.director.runScene(transition);
				return true;
			}

		}, this);

		this.rootNode.getChildByName("ohh").getChildByName("retry").addTouchEventListener(function (button,event) {
			if (event == 0) {
				var next = new GameScene();
				var transition = new cc.TransitionFade(0.2, next , cc.color(255, 255, 255, 255));
				cc.director.runScene(transition);
			}
		}, this);
		
		var go = this.rootNode.getChildByName("ohh").getChildByName("go");
		go.setVisible(false);
		go.setTouchEnabled(false);
		var panel = this.rootNode.getChildByName("ohh");
		var strip = new cc.LayerColor(cc.color(237, 229, 218), 472, 62);
		strip.setPosition(32, 250);
		panel.addChild(strip, 10);
		var message = new cc.LabelTTF("Rest on islands next time!", "Vanilla", 30);
		message.setColor(cc.color(33, 75, 61));
		message.setPosition(236, 31);
		strip.addChild(message);
		panel.getChildByName("home").x = 185;
		panel.getChildByName("retry").x = 350;
	},

	show: function () {
		this.world.freeze(true);
		this.rootNode.setVisible(true);
		this.rootNode.setOpacity(255);
		this.timeline.play('open', false);
	},
	
	hide: function () {
		this.rootNode.setVisible(false);
	}

});

var Victory = cc.Layer.extend({
	ctor: function (world) {
		this._super();
		this.world = world;
		this._ccs = ccs.load(res.Victory_json);
		this.rootNode = this._ccs.node;
		this.timeline = this._ccs.action;
		this.rootNode.runAction(this.timeline);
		this.timeline.gotoFrameAndPause(0);
		this.setPosition(cc.visibleRect.center);
		this.addChild(this.rootNode, 6500);
		this.rootNode.setVisible(false);
		this.flockSize = this.rootNode.getChildByName("victory").getChildByName("flock");
		this.totalFlaps = this.rootNode.getChildByName("victory").getChildByName("score");
		this.rootNode.getChildByName("victory").getChildByName("home").addTouchEventListener(function (button,event) {
			if (event == 0) {
				var next = new LobbyScene();
				var transition = new cc.TransitionFade(0.2, next , cc.color(255, 255, 255, 255));
				cc.director.runScene(transition);
				return true;
			}
		}, this);
		
		this.rootNode.getChildByName("victory").getChildByName("go").addTouchEventListener(function (button,event) {
			if (event == 0) {
				FM.CURRENT_CHAPTER = FM.CHAPTERS[FM.CURRENT_CHAPTER.N] || FM.CURRENT_CHAPTER;
				var next = new GameScene();
				var transition = new cc.TransitionFade(0.2, next , cc.color(255, 255, 255, 255));
				cc.director.runScene(transition);
			}
		}, this);
	},

	show: function () {
		this.world.freeze(true);
		this.rootNode.setVisible(true);
		this.rootNode.setOpacity(255);
		this.timeline.play("open", false);
		this.flockSize.setString(FM.FLOCK);
		this.totalFlaps.setString(FM.TOTAL_FLAPS);
		this.timeline.setLastFrameCallFunc(function () {
			this.timeline.clearLastFrameCallFunc();
			this.timeline.play("spin", true);
		}.bind(this))
	}
});

var FeatherStore = cc.Layer.extend({
	prices: [10,25,40],
	feathers: [1,3,5],
	ctor: function (world) {
		this._super();
		this.world = world;
		this._ccs = ccs.load(res.Store_json);
		this.rootNode = this._ccs.node;
		this.timeline = this._ccs.action;
		this.rootNode.runAction(this.timeline);
		this.timeline.gotoFrameAndPause(0);
		this.setPosition(cc.visibleRect.center);
		this.addChild(this.rootNode, 6500);
		this.rootNode.setVisible(false);
		this.feather1 = this.rootNode.getChildByName("store").getChildByName("feather1");
		this.feather2 = this.rootNode.getChildByName("store").getChildByName("feather2");
		this.feather3 = this.rootNode.getChildByName("store").getChildByName("feather3");
		
		this.rootNode.getChildByName("store").getChildByName("close").addTouchEventListener(function (button,event) {
			if (event == 0) {
				this.hide();
			}
		}, this);
				
		for (i= 1; i < 4; i++) {
			this.rootNode.getChildByName("store").getChildByName("price"+i).setString("x"+this.prices[i-1]);
			this['feather'+i].feathers = this.feathers[i-1];
			this['feather'+i].price = this.prices[i-1];
			this['feather'+i].addTouchEventListener(function (button,event) {
				if (event == 0 && FM.COINS >= button.price) {
					FM.FEATHER_COUNT += button.feathers;
					FM.COINS -= button.price;
				}
				cc.eventManager.dispatchCustomEvent("coin_update");
				this.updateButtons();
			}.bind(this), this);
		}
		
	},
	
	updateButtons: function () {
		if (FM.COINS >= this.prices[0]) {
			this.feather1.setEnabled(true)
			if (FM.COINS >= this.prices[1]) {
				this.feather2.setEnabled(true);
				if (FM.COINS >= this.prices[2]) {
					this.feather3.setEnabled(true);
				} else {
					this.feather3.setEnabled(false);
				}
			} else {
				this.feather2.setEnabled(false);
				this.feather3.setEnabled(false);
			}
			
		} else {
			this.feather1.setEnabled(false);
			this.feather2.setEnabled(false);
			this.feather3.setEnabled(false);
		}
	},
	
	show: function () {
		this.updateButtons();
		this.world.freeze(true);
		this.rootNode.setVisible(true);
		this.rootNode.setOpacity(255);
		this.timeline.play("open", false);
	},
	
	hide: function () {
		this.world.freeze(false);
		this.rootNode.setVisible(false);
		this.rootNode.setOpacity(255);
	}
});

var Pause = cc.Layer.extend({
	ctor: function (world) {
		this._super();
		this.world = world;
		var _ccs = ccs.load(res.PauseMenu_json);
		this.shadeLayer = new cc.LayerColor(cc.color(0,0,0,0));
		this.addChild(this.shadeLayer,10);
		this.rootNode = _ccs.node;
		this.timeline = _ccs.action;
		this.timeline.gotoFrameAndPause(0);
		this.rootNode.runAction(_ccs.action);
		this.addChild(this.rootNode, 6500);
		this.rootNode.setPosition(cc.visibleRect.center);
		this.rootNode.setVisible(false);
		

		var pauseNode = this.rootNode.getChildByName("pause");
		
		pauseNode.getChildByName("home").addTouchEventListener(function (button,event) {
			if (event == 0) {
				var next = new LobbyScene();
				var transition = new cc.TransitionFade(0.2, next , cc.color(255, 255, 255, 255));
				cc.director.runScene(transition);
				return true;
			}

		}, this);

		pauseNode.getChildByName("retry").addTouchEventListener(function (button,event) {
			if (event == 0) {
				var next = new GameScene();
				var transition = new cc.TransitionFade(0.2, next , cc.color(255, 255, 255, 255));
				cc.director.runScene(transition);
			}
		}, this);
		
		pauseNode.getChildByName("play").addTouchEventListener(this.hide, this);

		SettingsToggle(pauseNode);
		
	},
	
	show: function () {
		FM.GAME_PAUSED = true;
		this.world.freeze(true);
		this.shadeLayer.runAction(cc.fadeTo(0.2,180));
		this.rootNode.setVisible(true);
		this.rootNode.setOpacity(255);
		this.timeline.play("open", false);
		
	},
	
	hide: function () {
		FM.GAME_PAUSED = false;
		this.shadeLayer.runAction(cc.fadeTo(0.2,0));
		this.world.freeze(false);
		this.rootNode.setVisible(false);
		this.rootNode.setOpacity(255);
	}
});


var SettingsToggle = function (node) {
		// The panel artwork has a baked-in music label. Cover it in both
		// original panels and use that switch for the route compass.
		function bind(prefix, key, label) {
			var yes = node.getChildByName(prefix + "-on");
			var plate = new cc.LayerColor(cc.color(179, 219, 207), 156, 55);
			plate.setPosition(yes.x - 183, yes.y - 28);
			node.addChild(plate, 10);
			var title = new cc.LabelTTF(label, "Vanilla", 36);
			title.setColor(cc.color(33, 75, 61));
			title.setPosition(75, 28);
			plate.addChild(title);
			var no = node.getChildByName(prefix + "-off");
			function render() {
				yes.setVisible(FM[key]);
				no.setVisible(!FM[key]);
			}
			function toggle(button, event) {
				if (event !== 0) return;
				FM[key] = !FM[key];
				try {
					localStorage.setItem("featherman." + key.toLowerCase(), FM[key] ? "on" : "off");
				} catch (_) {}
				render();
			}
			yes.addTouchEventListener(toggle, yes);
			no.addTouchEventListener(toggle, no);
			render();
		}
		bind("m", "GUIDE", "Guide");
		bind("s", "SOUND", "Sound");

	};

