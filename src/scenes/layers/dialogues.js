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
			onTouchEnded: function (touches, event) {
				var target = event.getCurrentTarget();  
				target.getParent().stopHatching();
				return true;
			}
		});
		this.hatchListener.setEnabled(false);
		this.hatchListener.retain();
		cc.eventManager.addListener(this.hatchListener, this.hatchingUi);
		this.hide();
	},

	startHatching: function () {
		var frame = this.timeline.getCurrentFrame() || 0
		this.timeline.gotoFrameAndPlay(0,85,frame,false);
		this.timeline.setLastFrameCallFunc(function () {
			this.successfulHatch();
		}.bind(this))
	},

	successfulHatch: function () {
		this.hide();
		FM.STICKS = FM.STICKS - 3;
		cc.eventManager.dispatchCustomEvent('successful_hatch');
		if (FM.SOUND) {cc.audioEngine.playEffect(res.Babybird_mp3, false)}
	},
	
	stopHatching: function () {
		this.timeline.pause();
	},

	show: function () {

		this.hatchListener.setEnabled(true);
		this.hatchingUi.setVisible(true);
		this.resume();
		this.hatchingUi.resume();
	},
	
	hide: function () {
		this.timeline.gotoFrameAndPause(0);
		this.hatchListener.setEnabled(false);
		this.hatchingUi.setVisible(false);
		this.pause();
		this.hatchingUi.pause();
	},
	
	onExit: function () {
		this.hatchListener.release();
		this._super();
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
				var transition = cc.TransitionFade(0.2, next , cc.color(255, 255, 255, 255));
				cc.director.replaceScene(transition);
				return true;
			}

		}, this);
		
		this.rootNode.getChildByName("revive").getChildByName("pay feather").addTouchEventListener(function (button,event) {
			if (event == 0) {
				FM.SOUND = this.sound;
				this.world.bird.useFeather();
				this.rootNode.runAction(cc.sequence(cc.fadeOut(0.3),cc.callFunc(function () {
					this.rootNode.setVisible(false);
				}, this)));
				this.world.resume();
				return true;
			}

		}, this);
	},

	show: function () {
		this.world.pause();
		this.sound = FM.SOUND
		if (FM.SOUND) {cc.audioEngine.playEffect(res.Continue_mp3, false);}
		FM.SOUND = false;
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
				var transition = cc.TransitionFade(0.2, next , cc.color(255, 255, 255, 255));
				cc.director.replaceScene(transition);
				return true;
			}

		}, this);

		this.rootNode.getChildByName("ohh").getChildByName("retry").addTouchEventListener(function (button,event) {
			if (event == 0) {
				var next = new GameScene();
				var transition = cc.TransitionFade(0.2, next , cc.color(255, 255, 255, 255));
				cc.director.replaceScene(transition);
			}
		}, this);
		
		this.rootNode.getChildByName("ohh").getChildByName("go").addTouchEventListener(function (button,event) {
			if (event == 0) {
				this.rootNode.runAction(
					cc.sequence(
						cc.fadeOut(0.3),
						cc.callFunc(this.hide, this),
						cc.callFunc(this.ui.featherStore.show, this.ui.featherStore)
				));
			}
		}, this);
		
		
	},

	show: function () {
		this.world.pause();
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
				FM.SOUND = this.sound;
				var next = new LobbyScene();
				var transition = cc.TransitionFade(0.2, next , cc.color(255, 255, 255, 255));
				cc.director.replaceScene(transition);
				return true;
			}
		}, this);
		
		this.rootNode.getChildByName("victory").getChildByName("go").addTouchEventListener(function (button,event) {
			if (event == 0) {
				FM.SOUND = this.sound;
				FM.CURRENT_CHAPTER = FM.CHAPTERS[FM.CURRENT_CHAPTER.N];
				var next = new GameScene();
				var transition = cc.TransitionFade(0.2, next , cc.color(255, 255, 255, 255));
				cc.director.replaceScene(transition);
			}
		}, this);
	},

	show: function () {
		this.world.pause();
		this.sound = FM.SOUND;
		FM.SOUND = false;
		this.rootNode.setVisible(true);
		this.rootNode.setOpacity(255);
		this.timeline.play("open", false);
		this.flockSize.setString(FM.FLOCK);
		this.totalFlaps.setString(FM.TOTAL_FLAPS);
		this.timeline.setLastFrameCallFunc(function () {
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
				if (event == 0) {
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
		this.world.pause();
		this.rootNode.setVisible(true);
		this.rootNode.setOpacity(255);
		this.timeline.play("open", false);
	},
	
	hide: function () {
		this.world.resume();
		this.rootNode.setVisible(false);
		this.rootNode.setOpacity(255);
	}
});

var Pause = cc.Layer.extend({
	ctor: function (world) {
		this._super();
		this.world = world;
		var _ccs = ccs.load(res.PauseMenu_json);
		this.shadeLayer = cc.LayerColor(cc.color(0,0,0,0));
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
				var transition = cc.TransitionFade(0.2, next , cc.color(255, 255, 255, 255));
				cc.director.replaceScene(transition);
				return true;
			}

		}, this);

		pauseNode.getChildByName("retry").addTouchEventListener(function (button,event) {
			if (event == 0) {
				var next = new GameScene();
				var transition = cc.TransitionFade(0.2, next , cc.color(255, 255, 255, 255));
				cc.director.replaceScene(transition);
			}
		}, this);
		
		pauseNode.getChildByName("play").addTouchEventListener(this.hide, this);

		MusicToggle(pauseNode);
		
	},
	
	show: function () {
		FM.GAME_PAUSED = true;
		this.world.pause();
		this.shadeLayer.runAction(cc.fadeTo(0.2,180));
		this.rootNode.setVisible(true);
		this.rootNode.setOpacity(255);
		this.timeline.play("open", false);
		
	},
	
	hide: function () {
		FM.GAME_PAUSED = false;
		this.shadeLayer.runAction(cc.fadeTo(0.2,0));
		this.world.resume();
		this.rootNode.setVisible(false);
		this.rootNode.setOpacity(255);
	}
});


var MusicToggle = function (node) {
		var musicOn = node.getChildByName("m-on");
		var musicOff = node.getChildByName("m-off");
		var soundOn = node.getChildByName("s-on");
		var soundOff = node.getChildByName("s-off");
		
		FM.MUSIC ? musicOff.setVisible(false) : musicOn.setVisible(false);
		FM.SOUND ? soundOff.setVisible(false) : soundOn.setVisible(false);
		
		var toggleMusic = function (button,event) {
			if (event != 0) {return}
			FM.MUSIC = !FM.MUSIC;
			if (FM.MUSIC) {
				musicOff.setVisible(false);
				musicOn.setVisible(true);
				cc.audioEngine.playMusic(res.Sunday_mp3, true);
			} else {
				musicOn.setVisible(false);
				musicOff.setVisible(true);
				cc.audioEngine.stopMusic();
			}

		}
		
		var toggleSound = function (button,event) {
			if (event != 0) {return}
			FM.SOUND = !FM.SOUND;
			FM.SOUND ? soundOff.setVisible(false) : soundOn.setVisible(false);
			FM.SOUND ? soundOn.setVisible(true)   : soundOff.setVisible(true);
		}
		
		musicOn.addTouchEventListener(toggleMusic, musicOn);
		musicOff.addTouchEventListener(toggleMusic, musicOff);
		soundOn.addTouchEventListener(toggleSound, soundOn);
		soundOff.addTouchEventListener(toggleSound, soundOff);
	};

