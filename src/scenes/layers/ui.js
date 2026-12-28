var UILayer = cc.Layer.extend({
	ctor: function (world) {
		this._super();
		cc.spriteFrameCache.addSpriteFrames(res.InGameUi_plist);
		
		this.world = world;
		this.staminaDisplay = FM.STAMINA;
				
		this.gameUi = ccs.load(res.Ui_json).node;
		this.gameUi.setPosition(cc.visibleRect.topLeft);
		
		this.featherCount = this.gameUi.getChildByName("featherCount");
		this.flockSize = this.gameUi.getChildByName('flockSize');
		this.staminaBar = this.gameUi.getChildByName('staminaBar');
		 
		this.featherCount = this.gameUi.getChildByName("featherCount");
		this.flockSize = this.gameUi.getChildByName('flockUi').getChildByName('flocksize');
		this.staminaBar = this.gameUi.getChildByName('staminaBar');
		this.coinCount = this.gameUi.getChildByName("coinCount");

		this.pauseButton = new cc.Sprite("#spritesheets/inGameUi/hud/pause-07.png");
		this.pauseButton.setAnchorPoint(cc.p(1.1,1.1));
		this.pauseButton.setPosition(cc.pSub(cc.visibleRect.topRight,cc.p(2,2)));
		
		this.mileage = this.gameUi.getChildByName("flaps");
		this.mileage.setVisible(false);
		this.gameUi.getChildByName("flockUi").getChildByName("level").setString("LEVEL " + FM.CURRENT_CHAPTER.N);

		
		this.pauseLayer = new Pause(world);
		this.questWindow = new QuestLayer(world);
		this.revive = new Revive(world);
		this.nofeathers = new NoFeathers(world, this);
		this.hatchingUi = new Hatching(world);
		this.victory = new Victory(world);
		this.featherStore = new FeatherStore(world);
		var purchase = this.gameUi.getChildByName("purchase");
		purchase.setTouchEnabled(false);
		purchase.setVisible(false);
		cc.log("Loading Game UI...");
		this.addChild(this.gameUi, 6000);
    cc.log("Loading Pause Button...");
		this.addChild(this.pauseButton, 7001);
    cc.log("Loading Pause Layer...");
		this.addChild(this.pauseLayer, 7000);
    cc.log("Loading Quest Window...");
		this.addChild(this.questWindow,6600);
    cc.log("Loading Revive...");
		this.addChild(this.revive,6500);
    cc.log("Loading No Feathers...");
		this.addChild(this.nofeathers,6500);
    cc.log("Loading Hatching UI...");
		this.addChild(this.hatchingUi,5400);
    cc.log("Loading Victory...");
		this.addChild(this.victory,6500);
    cc.log("Loading Feather Store...");
		this.addChild(this.featherStore, 6500);
		this.coinUpdate();
		this.scheduleUpdate();
		
		this.init();
	},
	
	init: function () {
		this.pauseListener = cc.EventListener.create({
			event: cc.EventListener.TOUCH_ONE_BY_ONE,
			swallowTouches: true,
			onTouchBegan: function (touch, event) {
				var target = event.getCurrentTarget();  

				//Get the position of the current point relative to the button
				var locationInNode = target.convertToNodeSpace(touch.getLocation());    
				var s = target.getContentSize();
				var rect = cc.rect(0, 0, s.width, s.height);
				if (cc.rectContainsPoint(rect, locationInNode)) {
					if (!FM.GAME_PAUSED) {
						this.hatchingUi.stopHatching();
						this.pauseLayer.show();
					} else if (this.pauseLayer.rootNode.isVisible()) {
						this.pauseLayer.hide();
					} 
					return true;
				}				
				return false;
			}.bind(this),
		});
		
		this.velocityListener = cc.EventListener.create({
			event: cc.EventListener.TOUCH_ONE_BY_ONE,
			swallowTouches: true,
			onTouchBegan: this.setVelocityOrigin,
			onTouchMoved: this.setVelocity,
			onTouchCancelled: function () { FM.VELOCITY = cc.p(0,0); },
			onTouchEnded: this.resetVelocity
		});
		
		this.hatchingUiListener = cc.EventListener.create({
			event: cc.EventListener.CUSTOM,
			eventName: "hatching",
			callback: function () {
				this.hatchingUi.show();
			}.bind(this),
		});  
		
		this.hatchingExitListener = cc.EventListener.create({
			event: cc.EventListener.CUSTOM,
			eventName: "hatching_exit",
			callback: function () {
				this.hatchingUi.hide();
			}.bind(this),
		});
		
		this.reviveListener = cc.EventListener.create({
			event: cc.EventListener.CUSTOM,
			eventName: "no_stamina",
			callback: function () {
				FM.FEATHER_COUNT > 0 ? this.revive.show() : this.nofeathers.show();
			}.bind(this)
		});
		
		this.coinListener = cc.EventListener.create({
			event: cc.EventListener.CUSTOM,
			eventName: "coin_update",
			callback: this.coinUpdate.bind(this)
		});
		
		this.victoryListener = cc.EventListener.create({
			event: cc.EventListener.CUSTOM,
			eventName: "chapter_done",
			callback: function () {this.victory.show()}.bind(this)
		});
		
		this.storeListener = cc.EventListener.create({
			event: cc.EventListener.CUSTOM,
			eventName: "bird_area_land",
			callback: function (event) {
				if (event.getUserData().area.type !== "store") return;
				// Let the tutorial guide finish before opening the coin exchange.
				this.scheduleOnce(function () {
					if (this.questWindow.open) this.questWindow.onClose = this.featherStore.show.bind(this.featherStore);
					else this.featherStore.show();
				}, 0);
			}.bind(this)
		})

		cc.eventManager.addListener(this.pauseListener, this.pauseButton);
		cc.eventManager.addListener(this.velocityListener, this);
		cc.eventManager.addListener(this.hatchingUiListener, this);
		cc.eventManager.addListener(this.hatchingExitListener, this);
		cc.eventManager.addListener(this.reviveListener, this);
		cc.eventManager.addListener(this.coinListener, this);
		cc.eventManager.addListener(this.victoryListener, this);
		cc.eventManager.addListener(this.storeListener, this);
	},
	
	coinUpdate: function () {
		this.coinCount.setString(FM.COINS);
	},
	
	setVelocityOrigin: function (touch, event) {
		var target = event.getCurrentTarget();
		if (FM.GAME_PAUSED || target.hatchingUi.hatchingUi.isVisible()) return false;
		target.velocityOrigin = touch.getLocation();
		return true;
	},
	
	setVelocity: function (touch, event) {
		var target = event.getCurrentTarget();
		if (FM.GAME_PAUSED) return false;
		var distance = cc.pSub(touch.getLocation(),target.velocityOrigin);
		if (cc.pLength(distance) > 40) {
			FM.VELOCITY = cc.pNormalize(distance);
		}
		
		return true;
	},

	resetVelocity: function (touch, event) {
		if (!FM.GAME_PAUSED && cp.v.lengthsq(FM.VELOCITY) < 0.1) {
			var event = new cc.EventCustom("flock_stop");
			cc.eventManager.dispatchEvent(event); 
		}
		FM.VELOCITY = cc.p(0,0);
		return true;
	},
	
	update: function (dt) {
		this.staminaDisplay += Math.min(1, dt * 5) * (FM.STAMINA - this.staminaDisplay);
		if (FM.STAMINA < 0.3*FM.MAXSTAMINA && !this.staminaBlinking) {
			this.staminaBlinking = true;
			
			this.staminaBar.setColor(cc.color(240, 10, 10, 255));
			this.staminaBar.runAction(cc.repeatForever(cc.blink(0.3, 1)));
			this.staminaBar.runAction(cc.repeatForever(
					cc.sequence(cc.callFunc(function (){
				if (!FM.GAME_PAUSED && FM.SOUND) cc.audioEngine.playEffect(res.Siren_mp3, false);
			}
			), cc.delayTime(1))));
		} else if (FM.STAMINA > 0.3*FM.MAXSTAMINA && this.staminaBlinking) {
			this.staminaBlinking = false;
			this.staminaBar.setColor(cc.hexToColor("#FCEE21"));
			this.staminaBar.setVisible(true);
			this.staminaBar.stopAllActions();
		}

		this.mileage.setString(parseInt(FM.TOTAL_FLAPS));
		this.staminaBar.setPercent(this.staminaDisplay*100/FM.MAXSTAMINA);    	
		this.flockSize.setString(parseInt(FM.FLOCK));
		this.featherCount.setString(parseInt(FM.FEATHER_COUNT));
	},

});
