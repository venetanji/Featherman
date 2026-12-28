var Script = cc.Class.extend({
	npc: [],
	listeners: [],
	ctor: function (gamescene) {
		this.listeners = [];
		this.world = gamescene.gameLayer;
		this.ui = gamescene.uiLayer;
		this.space = this.world.space;
		this.quests = FM.CURRENT_CHAPTER.QUESTS;
		this["setupChapter"+FM.CURRENT_CHAPTER.N].bind(this).call();
	},
	
	setupFlock: function () {
		this.flock = [];
		for (var i = 0; i < FM.CURRENT_CHAPTER.FLOCK_START; i++) {
			var npc = new Bird(this.space,cc.p(FM.CURRENT_CHAPTER.START.x + i*50,FM.CURRENT_CHAPTER.START.y - 100));
			this.flock.push(npc);
			this.world.addBird(npc);
			if (i > Math.floor(FM.CURRENT_CHAPTER.FLOCK_START/2)-2 && i < Math.floor(FM.CURRENT_CHAPTER.FLOCK_START/2)+2) {
				npc.setScale(0.3 + cc.random0To1()*.1);
			} else {
				npc.setScale(0.2 + cc.random0To1()*.1);
			}

			if (i > 0) {
				this.flock[i-1].joinBird(npc);
			}
		}
	},
	
	attachPlayerToFlock: function () {
		var center = Math.floor(FM.CURRENT_CHAPTER.FLOCK_START/2);
		this.world.bird.joinBird(this.flock[center]);
		this.world.bird.joinBird(this.flock[center++]);
	},
	
	createObstacles: function () {
		for (var i = 0; i < FM.CURRENT_CHAPTER.OBSTACLES.RAIN; i++) 	 { new Rain(this.world);}
		for (var i = 0; i < FM.CURRENT_CHAPTER.OBSTACLES.TYPHOON; i++) 	 { new Typhoon(this.world);}
		for (var i = 0; i < FM.CURRENT_CHAPTER.OBSTACLES.SPACESHIP; i++) { new Spaceship(this.world);}
		for (var i = 0; i < FM.CURRENT_CHAPTER.OBSTACLES.AIRPLANE; i++)  { new Airplane(this.world);}
		for (var i = 0; i < FM.CURRENT_CHAPTER.OBSTACLES.STORM; i++)     { new Storm(this.world)};
	},
	
	loadTutorial: function () {
		this._map = new cc.TMXTiledMap(res.Chapter1_tmx);
		this.areas = this._map.getObjectGroup("areas").getObjects();
		var stickSpawning = this._map.getObjectGroup("stickSpawning").getObjects();
		var coinSpawning = this._map.getObjectGroup("coinSpawning").getObjects();
		
		this.spawnCoins = function () {
			var areaIdx = Math.floor(coinSpawning.length*cc.random0To1());
			var spawningArea = coinSpawning[areaIdx];
			var x = cc.random0To1()*spawningArea.width  + spawningArea.x;
			var y = cc.random0To1()*spawningArea.height + spawningArea.y;
			this.place(cc.p(x,y));
		}
		
		this.spawnSticks = function () {
			var areaIdx = Math.floor(stickSpawning.length*cc.random0To1());
			var spawningArea = stickSpawning[areaIdx];
			var x = cc.random0To1()*spawningArea.width  + spawningArea.x;
			var y = cc.random0To1()*spawningArea.height + spawningArea.y;
			this.place(cc.p(x,y));
		}
		
		for (var i = 0; i < 10; i++) {
			var coin = new Coin(this.world);
			this.world.collectibles.push(coin);
			coin.generatePosition = this.spawnCoins.bind(coin);
			coin.hide();
		}
		
		for (var i = 0; i < 6; i++) {
			var stick = new Stick(this.world);
			this.world.collectibles.push(stick);
			stick.generatePosition = this.spawnSticks.bind(stick);
			stick.hide();
		}
		
		
		for (var Y = 0; Y < 2; Y++) {
			var tile = new cc.Sprite(res["Chapter1_"+Y]);
			tile.setAnchorPoint(cc.p(0,0));
			tile.setPosition(0,2048-2048*Y);
			this.world._map.addChild(tile, 100);
		}
		for (var i = 0; i < this.areas.length; i++) {
			var area  = this.areas[i];
			var spawnPoint = cc.p(area);
			area.body = new cp.StaticBody();
			area.body.p = cc.p(area.x,area.y);
			var verts = [];
			for (var j = 0; j < area.polygonPoints.length; j++) {
				verts.push(+area.polygonPoints[j].x);
				verts.push(-area.polygonPoints[j].y);
			}
			area.shape = new cp.PolyShape(area.body, verts, cp.vzero);
			area.centroid = cc.pAdd(cp.centroidForPoly(verts), spawnPoint);
			area.shape.setCollisionType(FM.TAGS.AREA);
			area.shape.setSensor(true);
			var fmdata = {
					type: area.name === "store" ? "store" : area.type === "cliff" ? "cliff" : "island",
					terrain: (area.name == "store" ? "wintering" : area.type),
					name: area.name,
					pos: area.centroid
			}
			
			area.shape.data = fmdata;
			if (area.name === "store") this.world.storeTarget = area.centroid;
			if (area.type === "cliff") this.world.cliffs.push(area.centroid);
			area.shape.group = 0;
			this.world.space.addStaticShape(area.shape);

			if (area.type == "wetland") {
				var particle = new cc.ParticleSystem(res.Wetland_plist);
				particle.setPositionType(cc.ParticleSystem.TYPE_RELATIVE);
				particle.setPosition(area.centroid);
				this.world._map.addChild(particle,1000);
				particle.resetSystem();
			}

			if (FM.COLLECTABLE_TYPES[area.type]) {
				var collectible = new Collectible(FM.COLLECTABLE_TYPES[area.type],area.centroid,this.world);
				this.world.collectibles.push(collectible);
				this.world._map.addChild(collectible, 500);				
			}
		}
	},
	
	

	setupChapter1: function () {
		//this.setupFlock();
		//this.attachPlayerToFlock();
		//cc.eventManager.dispatchCustomEvent("chapter_done");
		this.loadTutorial();
		var player = this.world.bird;
		player.stamina = 20;
		player.flapPower = 30;
		player.setScale(0.7);
		
		for (var i = 0; i < this.world.sticks.length; i++) {
			var stick = this.world.sticks[i];
			stick.collided = true
			stick.hide();
		}
		FM.MAXSTAMINA = 1000;
		FM.STAMINA = FM.MAXSTAMINA;
		FM.SEASON_SPEED = 200;
		this.seasonListener = cc.EventListener.create({
			event: cc.EventListener.CUSTOM,
			eventName: "min_winter",
			callback: function () {
				this.world.seasons.waitForLesson = !FM.HATCHED;
				this.seasonListener.setEnabled(false);
			}.bind(this)
		});
		this.addListener(this.seasonListener);
		cc.eventManager.addListener(this.seasonListener,this.world);
		
		this.winterListener = cc.EventListener.create({
			event: cc.EventListener.CUSTOM,
			eventName: "bird_enter_winter",
			callback: function () {
				this.ui.questWindow.show([
                  "Winter!",
                  "Make sure you stay out of it..."
                 ]);	
				this.winterListener.setEnabled(false);
			}.bind(this)
		});
		
		this.addListener(this.winterListener);
		cc.eventManager.addListener(this.winterListener,this.world);

		var uiLayer = this.ui.gameUi;
		uiLayer.getChildByName("coinUi").setVisible(false);
		//uiLayer.getChildByName("addCoins").setVisible(false);
		uiLayer.getChildByName("coinCount").setVisible(false);
    uiLayer.getChildByName("purchase").setVisible(false);
		
		uiLayer.getChildByName("featherUi").setVisible(false);
		//uiLayer.getChildByName("addFeathers").setVisible(false);
		uiLayer.getChildByName("featherCount").setVisible(false);

		uiLayer.getChildByName("staminaUi").setVisible(false);
		uiLayer.getChildByName("staminaBar").setVisible(false);
		

		uiLayer.getChildByName("flockUi").setVisible(false);
		
		
		this.tut1();
		
	},
	
	coinHint: function () {
		this.coinListener.setEnabled(false);
		if (this.ui.featherStore.rootNode.visible) return;
		var uiLayer = this.ui.gameUi;
		uiLayer.getChildByName("coinUi").setVisible(true);
		//uiLayer.getChildByName("addCoins").setVisible(true);
		uiLayer.getChildByName("coinCount").setVisible(true);

		this.ui.questWindow.show([
		                          "Money. Get greedy!",
		                          "I will sell you stuff"
		                          ]);

	},
	
	tut1: function () {
		//cc.eventManager.dispatchCustomEvent("chapter_done");
		this.featherman = new Featherman(this.world, cc.p(FM.CURRENT_CHAPTER.START.x,FM.CURRENT_CHAPTER.START.y+200));
		this.featherman.teleport(cc.p(930,1110));
		this.mask = new cc.Sprite(res.Mask1_png);
		this.mask.setPosition(927,1154);
		var tutorialMask = new cc.ClippingNode(this.mask);
		this.tutorialMask = tutorialMask;
		tutorialMask.setContentSize(this.world.mapWidthPx, this.world.mapHeightPx);
		tutorialMask.setInverted(true);
		tutorialMask.setAnchorPoint(0, 0);
		tutorialMask.setAlphaThreshold(0.5);
		tutorialMask.setCascadeOpacityEnabled(true);

		this.grayLayer = new cc.LayerColor(cc.color(0,0,0,180),this.world.mapWidthPx, this.world.mapHeightPx);
		tutorialMask.addChild(this.grayLayer);
		this.world._map.addChild(tutorialMask, 900);
		
		this.stepListener = cc.EventListener.create({
			event: cc.EventListener.CUSTOM,
			eventName: "bird_area_land",
			callback: this.areaStep.bind(this)
		});
		this.nextTutArea = "tut1";
		this.addListener(this.stepListener);
		cc.eventManager.addListener(this.stepListener, this.world);


		this.tutorialHints = new cc.Node();
		var tutorialHints = this.tutorialHints;
		
		this.hand = ccs.load(res.TutHand_json).node;
		var hand = this.hand;
		hand.setAnchorPoint(0.35,0.5);
		
		hand.getChildByName('circle').setVisible(true);
		var handstart = cc.p(cc.visibleRect.center.x+200, 180);
		hand.setPosition(handstart);
		var sequence = cc.sequence(
				cc.moveTo(0.6,cc.p(cc.visibleRect.center.x+200, 250)),
				cc.delayTime(1),
				cc.fadeOut(0.2),
				cc.moveTo(0.05,handstart),
				cc.fadeIn(0.2));
		hand.runAction(cc.repeatForever(sequence));
		this.ui.addChild(this.tutorialHints, 5500);
		this.tutorialHints.addChild(hand, 5500);
		
		this.hint = new cc.LabelTTF();
		this.hint.setFontName("Vanilla");
		this.hint.setDimensions(420,300);
		this.hint.setHorizontalAlignment(cc.TEXT_ALIGNMENT_CENTER);
		this.hint.setVerticalAlignment(cc.VERTICAL_TEXT_ALIGNMENT_CENTER);
		this.hint.setFontSize(35);
		this.hint.setString("SLIDE and HOLD in the direction you want to FLY");
		this.hint.setPosition(cc.p(320,228));
		this.hint.runAction(cc.repeatForever(cc.sequence(cc.scaleTo(1,1.03),cc.scaleTo(1,1))))
		this.tutorialHints.addChild(this.hint,5500);
		this.tapListener = cc.EventListener.create({
			event: cc.EventListener.CUSTOM,
			eventName: "exit_area",
			callback: function (event) {
				data = event.getUserData();
				this.hint.setString("TAP anywhere on the screen to LAND");
				this.hand.getChildByName('circle').setVisible(false);
				this.hand.stopAllActions();
				var tapMotion = this.hand.getChildByName('line');
				tapMotion.setVisible(true);
				tapMotion.runAction(cc.repeatForever(cc.sequence(cc.delayTime(1),cc.blink(0.5,1))));
				this.tapListener.setEnabled(false);
			}.bind(this)
		});
		this.addListener(this.tapListener);
		cc.eventManager.addListener(this.tapListener, this.world);
		
	},

	areaEntertut1: function () {
		this.tutorialMask.runAction(cc.sequence(cc.fadeTo(1, 0), cc.callFunc(function () {
			this.mask.setTexture(res.Mask2_png);
			this.mask.setPosition(644,1569);
		},this)));

		this.hint.setVisible(false);
		this.hand.setVisible(false);
		this.ui.questWindow.show([
			"Good landing!",
			"So, you want to be a flock leader?",
			"I will gift you the special power of Feathers!",
		], this.tut2.bind(this));
	},

	tut2: function () {
		FM.MAXSTAMINA = 20;
		FM.STAMINA = FM.MAXSTAMINA;
		var uiLayer = this.ui.gameUi;
		var ui = uiLayer.getChildByName("staminaUi");
		var bar = uiLayer.getChildByName("staminaBar");
		uiLayer.getChildByName("featherUi").setVisible(true);
		//uiLayer.getChildByName("addFeathers").setVisible(true);
		uiLayer.getChildByName("featherCount").setVisible(true);
		
		var player = this.world.bird;
		player.flapPower = 35;
		FM.MAXSPEED = 350;
		this.featherman.teleport(cc.p(644,1569));
		ui.setVisible(true);
		bar.setVisible(true);
		ui.runAction(cc.blink(2, 10));
		bar.runAction(cc.blink(2, 10));
		
		this.tutorialMask.runAction(cc.sequence(cc.fadeTo(0.2, 180),cc.callFunc(this.showTut2Hints, this)));
	},
	
	showTut2Hints: function () {
		this.hint.stopAllActions();
		this.hint.setString("FLYING will drain your energy. Land on islands to recharge!");
		this.hint.setPosition(cc.p(cc.visibleRect.center.x,238));
		this.hint.setVisible(true);
		this.nextTutArea = "tut2";
		this.stepListener.setEnabled(true);
	},
	
	areaEntertut2: function () {
		this.hint.setVisible(false);
		this.tutorialMask.runAction(cc.fadeTo(1, 0));
		this.rescue = new Bird(this.space,cc.p(386,2017));
		this.world.addBird(this.rescue);
		this.rescue.land();
		this.rescue.runAction(cc.blink(2,10));
		this.rescue.setScale(0.6);
		this.rescue.stamina = 15;
		this.rescue.setLoose();
		this.ui.questWindow.show([
		  "Hey, can you help me out with her?",
		  "I think she is stuck!"
		], this.tut3.bind(this));
	},
	
	tut3: function () {
		this.featherman.teleport(cc.p(730,2350));
		this.nextTutArea = "rescue";
		this.flockJoinListener = cc.EventListener.create({
			event: cc.EventListener.CUSTOM,
			eventName: "flock_join",
			callback: function () {
				this.nextTutArea = "tut3";
				this.stepListener.setEnabled(true);
				this.flockJoinListener.setEnabled(false);
			}.bind(this)
		});
		this.addListener(this.flockJoinListener);
		cc.eventManager.addListener(this.flockJoinListener, this.world);
	},
	
	areaEntertut3: function () {
		this.tutorialMask.runAction(cc.fadeTo(1, 0));
		this.hint.setVisible(false);
		this.ui.questWindow.show([
          "What a nice couple...",
          "Follow me North!"
        ], this.tut4.bind(this));
	},
	
	tut4: function () {
		this.featherman.teleport(cc.p(832,3735));
		this.nextTutArea = "tut4";
		this.stepListener.setEnabled(true);
	},
	
	areaEntertut4: function () {
		this.ui.questWindow.show([
          "You two should get busy!",
          "...collecting sticks."
         ], this.tut5.bind(this));
	},
	
	tut5: function () {
		this.featherman.deactivate();
		this.nextTutArea = "sticks";
		cc.eventManager.dispatchCustomEvent("max_winter");
		this.hint.setString("Collect 3 STICKS and LAND on CLIFFS to build your nest");
		this.hint.setPosition(cc.p(cc.visibleRect.center.x,238));
		this.hint.setVisible(true);
		
		this.nestListener = cc.EventListener.create({
			event: cc.EventListener.CUSTOM,
			eventName: "sticks_collected",
			callback: function () {
				this.nextTutArea = "tut5";
				this.nestListener.setEnabled(false);
				this.stepListener.setEnabled(true);
			}.bind(this)
		});
		this.addListener(this.nestListener);
		cc.eventManager.addListener(this.nestListener, this.world);
		
	},
	
	areaEntertut5: function () {
		this.hint.setVisible(false);
		this.ui.questWindow.show([
          "Take care of that egg now!"
        ], this.tut6.bind(this));
	},
	
	tut6: function () {
		this.nextTutArea = "egg";
		this.hint.setString("HOLD your finger on the egg to hatch!");
		this.hint.setPosition(cc.p(cc.visibleRect.center.x,170));
		this.hint.setVisible(true);
		this.hand.setPosition(cc.p(cc.visibleRect.center.x,240));
		this.hand.setVisible(true);
		this.hand.getChildByName('line').setVisible(false);
		this.hand.getChildByName('line').stopAllActions();
		var hold = this.hand.getChildByName("circle");
		hold.setVisible(true);

		this.hatchListener = cc.EventListener.create({
			event: cc.EventListener.CUSTOM,
			eventName: "successful_hatch",
			callback: this.tut7.bind(this)
		}); 
		this.addListener(this.hatchListener);
		cc.eventManager.addListener(this.hatchListener, this.world);
	},
	
	tut7: function () {
		this.hatchListener.setEnabled(false);
		this.hint.setVisible(false);
		this.hand.setVisible(false);
		
		this.coinListener = cc.EventListener.create({
			event: cc.EventListener.CUSTOM,
			eventName: "coin_update",
			callback: this.coinHint.bind(this)
		});

		this.addListener(this.coinListener);
		cc.eventManager.addListener(this.coinListener,this.world);
		
		this.ui.questWindow.show([
          "Congratulations you two!",
          "Winter is coming...",
          "Watch out for the rain on your way back south!"
          ], this.tut8.bind(this));
	},
	
	tut8: function () {
		this.world.seasons.waitForLesson = false;
		FM.SEASON_SPEED = 120;
		this.featherman.teleport(cc.p(this.world.mapWidthPx/2, 400));
		this.createObstacles();
		this.world.bird.hasVisitedStore = false;
		this.nextTutArea = "store";
		this.stepListener.setEnabled(true);
	},
	
	areaEnterstore: function () {
		this.world.bird.hasVisitedStore ? this.goalHint() : this.setGoal() ;
	},
	
	goalHint: function () {
		if (FM.FLOCK >= FM.CURRENT_CHAPTER.FLOCK_GOAL) {return}
		this.nextTutArea = "store";
		this.stepListener.setEnabled(true);
		
		this.ui.questWindow.show([
          "You still don't have enough birds!",
          "Go north and hatch more"
        ]);
	
	},
	
	setGoal: function () {
		this.world.bird.hasVisitedStore = true;
		this.coinListener.setEnabled(false);
		this.ui.gameUi.getChildByName("coinUi").setVisible(true);
		this.ui.gameUi.getChildByName("coinCount").setVisible(true);
		this.nextTutArea = "store";
		this.stepListener.setEnabled(true);
		
		this.ui.questWindow.show([
		                          "You made it! But it's not over yet...",
		                          "Can you grow your flock to 5 birds?",
		                          "It may take a few seasons, but I can wait."
		                          ]);

		var uiLayer = this.ui.gameUi;
		uiLayer.getChildByName("flockUi").setVisible(true);

		this.goalListener = cc.EventListener.create({
			event: cc.EventListener.CUSTOM,
			eventName: "goal_reached",
			callback: this.endChapter1.bind(this)
		}); 
		this.addListener(this.goalListener);
		cc.eventManager.addListener(this.goalListener, this.world);
	},
	
	
	endChapter1: function (event) {
		this.goalListener.setEnabled(false);
		this.ui.questWindow.show([
          "Awesome job!",
          "You are now a flock leader.",
          "I hope you are ready for the challenges ahead",
          "Because there will be many!"
         ], function () {cc.eventManager.dispatchCustomEvent("chapter_done")});
	},

	areaStep: function (event) {
		var data = event.getUserData();
		if (data.bird === this.world.bird && data.area.name == this.nextTutArea) {
			this.stepListener.setEnabled(false);
			this["areaEnter"+data.area.name].bind(this).call();
		}
	},

	setupChapter2: function () {

		this.createObstacles();
		var player = this.world.bird;
		this.featherman = new Featherman(this.world, cc.p(FM.CURRENT_CHAPTER.START.x,FM.CURRENT_CHAPTER.START.y+180));

		
		for (var i = 0; i < 3; i++) {
			this.spawnBird(this.world.bird.body.p, 0.6, 10, FM.TERRAIN.WINTERING)
		}
		
		this.spawnBird(this.world.bird.body.p, 0.75, 25, FM.TERRAIN.WINTERING);
		
		player.flapPower = 45;
		FM.MAXSPEED = 300;
		player.stamina = 30;
		player.setScale(0.7);
		
		this.goalListener = cc.EventListener.create({
			event: cc.EventListener.CUSTOM,
			eventName: "goal_reached",
			callback: this.endChapter.bind(this)
		}); 
		this.addListener(this.goalListener);
		cc.eventManager.addListener(this.goalListener, this.world);
		
	},
	
	setupChapter3: function () {

		this.createObstacles();
		var player = this.world.bird;
		this.featherman = new Featherman(this.world, cc.p(FM.CURRENT_CHAPTER.START.x,FM.CURRENT_CHAPTER.START.y+180));

		
		for (var i = 0; i < 3; i++) {
			this.spawnBird(this.world.bird.body.p, 0.65, 20, FM.TERRAIN.WINTERING)
		}
		
		for (var i = 0; i < 2; i++) {
			this.spawnBird(this.world.bird.body.p, 0.75, 35, FM.TERRAIN.WINTERING);
		}
		
		this.spawnBird(this.world.bird.body.p, 0.8, 45, FM.TERRAIN.WINTERING);
		

		player.flapPower = 55;
		FM.MAXSPEED = 400;
		player.stamina = 50;
		player.setScale(0.85);

		this.goalListener = cc.EventListener.create({
			event: cc.EventListener.CUSTOM,
			eventName: "goal_reached",
			callback: this.endChapter.bind(this)
		}); 
		this.addListener(this.goalListener);
		cc.eventManager.addListener(this.goalListener, this.world);

	},
	
	setupChapter4: function () {

		this.createObstacles();
		var player = this.world.bird;
		this.featherman = new Featherman(this.world, cc.p(FM.CURRENT_CHAPTER.START.x,FM.CURRENT_CHAPTER.START.y+180));

		
		for (var i = 0; i < 3; i++) {
			this.spawnBird(this.world.bird.body.p, 0.55, 10, FM.TERRAIN.WINTERING)
		}

		for (var i = 0; i < 2; i++) {
			this.spawnBird(this.world.bird.body.p, 0.65, 10, FM.TERRAIN.WINTERING);
		}

		this.spawnBird(this.world.bird.body.p, 0.8, 85, FM.TERRAIN.WINTERING);


		player.flapPower = 65;
		FM.MAXSPEED = 500;
		player.stamina = 100;
		player.setScale(0.9);

		this.goalListener = cc.EventListener.create({
			event: cc.EventListener.CUSTOM,
			eventName: "goal_reached",
			callback: this.endChapter.bind(this)
		}); 
		this.addListener(this.goalListener);
		cc.eventManager.addListener(this.goalListener, this.world);

	},
	
	spawnBird: function (position,scale,stamina,terrainStart) {
		var angle = this.world.birds.length * Math.PI / 3;
		var offset = cc.p(50 * Math.cos(angle), 50 * Math.sin(angle));
		var npc = new Bird(this.space,cc.pAdd(position,offset),terrainStart);
		this.world.birds.push(npc);
		this.world._map.addChild(npc, 1000);
		npc.land();
		npc.runAction(cc.blink(2,10))
		npc.setScale(scale);
		npc.stamina = stamina;
		npc.setLoose();
	},
	
	endChapter: function (event) {
		this.goalListener.setEnabled(false);
		this.ui.questWindow.show([
              "Awesome job!",
              "I hope you are ready for the challenges ahead",
              "Because there will be many!"
        ], function () {cc.eventManager.dispatchCustomEvent("chapter_done")});
	},
	
	addListener: function (listener) {
		this.listeners.push(listener);

	},
	
	removeAllListeners: function () {
		for (var i = 0; i < this.listeners.length; i++) {
			cc.eventManager.removeListener(this.listeners[i]);

		}
	}	
	
});