var WorldMapLayer = cc.Layer.extend({
  // Node.pause() only stops one node on HTML5. Freeze the whole simulation,
  // leaving the HUD, dialogue and nest timeline responsive.
  freeze: function (paused) {
    FM.GAME_PAUSED = paused;
    paused = paused || this.incubating;
    FM.VELOCITY = cc.p(0, 0);
    function visit(node) {
      var method = paused ? "pauseTarget" : "resumeTarget";
      node.scheduler[method](node);
      node.actionManager[method](node);
      node.getChildren().forEach(visit);
    }
    visit(this);
  },
  seasonMoving: false,
  ctor:function () {
    this._super();
    cc.spriteFrameCache.addSpriteFrames(res.IslandSP_plist);
    this.chapter = FM.CURRENT_CHAPTER.N;
    this._map = new cc.Node();
    this.mapHeightPx = FM.CURRENT_CHAPTER.HEIGHT;
    this.mapWidthPx  = FM.CURRENT_CHAPTER.WIDTH;
    this.mapRect = cc.rect(0, 0, this.mapWidthPx, this.mapHeightPx);
    this.mapArea = this.mapWidthPx*this.mapHeightPx;
    this._map.setAnchorPoint(cc.p(0,0));
    this.addChild(this._map, 100);
    
    this.sc = gcp.ShapeCache.getInstance();
    this.sc.processData(cc.loader.getRes(res.TileShapes_plist));
    
    
    var water = new cc.LayerColor(cc.hexToColor("8ec8a2"),this.mapWidthPx, this.mapHeightPx);
    for (var i = 0; i < this.mapArea/200000; i++) {
      var wave = new cc.Sprite(res.WaterWave_png);
      wave.setPosition(this.randomPos());
      water.addChild(wave);
    }
    
    this._map.addChild(water, 10);
    var colorStart = cc.hexToColor("07ffe5");
    var colorEnd = cc.hexToColor("072596");
    
    var i = 0;
    while (i < this.mapHeightPx) {
      var gradient1height = FM.random()*512+300;
      var gradient2height = FM.random()*512+400;
      var shade1 = new cc.LayerGradient(colorStart, colorEnd, cc.p(0, -1));
      var shade2 = new cc.LayerGradient(colorEnd, colorStart, cc.p(0, -1));
      shade1.setContentSize(this.mapWidthPx, gradient1height);
      shade1.setStartOpacity(100);
      shade1.setEndOpacity(150);
      shade1.setPosition(0,i);
      
      shade2.setContentSize(this.mapWidthPx, gradient2height);
      shade2.setStartOpacity(150);
      shade2.setEndOpacity(100);
      shade2.setPosition(0,i+gradient1height);
      
      water.addChild(shade1,20);
      water.addChild(shade2,20);
      i += gradient1height;
      i += gradient2height;
    } 

    this.space = new cp.Space();
    this.space.gravity = cp.v(0,0);
    this.space.damping = 0.7;

    cc.audioEngine.setEffectsVolume(0.9);
    cc.audioEngine.setMusicVolume(0.3);

    this.init();
  },
  
  collect: function (arbiter, space) {
    var shapes = arbiter.getShapes();
    this.removeCollectibleByShape(shapes[1],this.findBirdByShape(shapes[0]));
    
  },

  enterArea: function (arbiter, space) {
    var shapes = arbiter.getShapes();
    var bird = this.findBirdByShape(shapes[0]);
    var area = shapes[1].data;
    if (bird.currentAreas[area.name]) {
      bird.currentAreas[area.name]++
    } else {
      bird.currentAreas[area.name] = 1;;
      var event = new cc.EventCustom("enter_area");
      bird.areaTypes[area.type] ? bird.areaTypes[area.type].push(area) : bird.areaTypes[area.type] = [area];
      event.setUserData({bird: bird, area: area});
      if(bird.terrainStart) {bird.terrainStart = false};
      cc.eventManager.dispatchEvent(event);
      //cc.log("enter_area: "+area.name)
    }
  },

  exitArea: function (arbiter, space) {
    var shapes = arbiter.getShapes();
    
    var bird = this.findBirdByShape(shapes[0]);
    var area = shapes[1].data;
    
    if (bird.currentAreas[area.name]) {
      bird.currentAreas[area.name]--;
      //cc.log("Going out: "+bird.currentAreas[area.name].ref);
    } else { cc.log("Exiting area never entered"); return} 
    
    if (bird.currentAreas[area.name] == 0) {
      delete bird.currentAreas[area.name];
      if (area.type === "store") bird.atStore = false;
      var event = new cc.EventCustom("exit_area");
      event.setUserData({bird: bird, area: area});
      cc.eventManager.dispatchEvent(event);
      //cc.log("exit_area: "+area.name)
      if (bird.areaTypes[area.type]) {
        var idx = bird.areaTypes[area.type].indexOf(area)
        bird.areaTypes[area.type].splice(idx, 1);
      } else { bird.areaTypes[area.type] = [] } 
    }
    
  },
  
  joinFlock: function (arbiter,space) {
    var shapes = arbiter.getShapes();
    var looseBird = this.findBirdByShape(shapes[0]);
    var bird = this.findBirdByShape(shapes[1]);
    if (!this.bird.isInFlock(looseBird)) {
      this.bird.flock.push(looseBird);
      this.space.addPostStepCallback(function () {
        looseBird.joinBird(bird);
      });
    } 

  },

  findAreaByShape: function (shape) {
    for (var i = 0; i < this.areas.length; i++) {
      if (this.areas[i].shape == shape) {
        return this.areas[i];
        break;
      }
    }
  },
  
  findObstacleByShape: function (shape) {
    for (var i = 0; i < this.obstacles.length; i++) {
      if (this.obstacles[i].shape == shape) {
        return this.obstacles[i];
        break;
      }
    }
  },

  findBirdByShape: function (shape) {
    for (var i = 0; i < this.birds.length; i++) {
      if (this.birds[i].shape == shape) {
        return this.birds[i];
        break;
      }
    }
  },
  
  removeCollectibleByShape: function (shape,bird) {
    for (var i = 0; i < this.collectibles.length; i++) {
      if (this.collectibles[i].shape == shape) {
        this.collectibles[i].collect(bird);
        break;
      }
    }
  },
  
  birdEnterWinter: function (arbiter,space) {
    var shapes = arbiter.getShapes();
    var bird = this.findBirdByShape(shapes[1]);
    cc.eventManager.dispatchCustomEvent("bird_enter_winter", {bird: bird});
    bird.enterWinter();
  },
  
  birdExitWinter: function (arbiter,space) {
    var shapes = arbiter.getShapes();
    var bird = this.findBirdByShape(shapes[1]);
    cc.eventManager.dispatchCustomEvent("bird_exit_winter", {bird: bird});
    bird.exitWinter();
  },
  
  birdEnterObstacle: function (arbiter,space) {
    var shapes = arbiter.getShapes();
    var bird = this.findBirdByShape(shapes[0]);
    var obstacle = this.findObstacleByShape(shapes[1]);
    obstacle.onBirdEnter(bird);
    bird.applyModifiers();
    cc.eventManager.dispatchCustomEvent("bird_enter_obstacle", {bird: bird, obstacle: obstacle});
  },

  birdExitObstacle: function (arbiter,space) {
    var shapes = arbiter.getShapes();
    var bird = this.findBirdByShape(shapes[0]);
    var obstacle = this.findObstacleByShape(shapes[1]);
    obstacle.onBirdExit(bird);
    bird.applyModifiers();
    cc.eventManager.dispatchCustomEvent("bird_exit_obstacle", {bird: bird, obstacle: obstacle});
  },
  
  birdCollideEnemy: function (arbiter, space) {
    if (this.bird.isWaterLanded() && this.findBirdByShape(arbiter.getShapes()[0]) === this.bird) {
      this.shark.attack();
      FM.STAMINA = Math.max(0, FM.STAMINA - 0.15 * FM.MAXSTAMINA);
    }
  },
  
  addBird: function (bird) {
    this.birds.push(bird);
    this._map.addChild(bird, 1000);
  },
  
  init: function () {
    FM.reset();
    
    this.birds = [];
    this.islands = [];
    this.areas = [];
    this.obstacles = [];
    this.sticks = [];
    this.collectibles = [];
    this.cliffs = [];
    this.nest = new Nest(this);
    
    var staticBody = this.space.staticBody;
    var border = 0;
    var walls = [ new cp.SegmentShape( staticBody, cp.v(border,border), cp.v(this.mapWidthPx-border,border), 0 ),               // bottom
                  new cp.SegmentShape( staticBody, cp.v(border,this.mapHeightPx-(border*2)), cp.v(this.mapWidthPx-border,this.mapHeightPx-(border*2)), 0),    // top
                  new cp.SegmentShape( staticBody, cp.v(border,border), cp.v(border,this.mapHeightPx-border), 0),             // left
                  new cp.SegmentShape( staticBody, cp.v(this.mapWidthPx-border,border), cp.v(this.mapWidthPx-border,this.mapHeightPx-border), 0)  // right
    ];
    for( var i=0; i < walls.length; i++ ) {
      var shape = walls[i];
      shape.setElasticity(1);
      shape.setFriction(1);
      shape.group = 0;
      shape.setCollisionType(FM.TAGS.BOUNDARIES);
      this.space.addStaticShape( shape );
    }
//    
//    var debugNode = new cc.PhysicsDebugNode(this.space);
//    debugNode.visible = true;
//    this._map.addChild(debugNode,12000);

    this.bird = new Player(this.space, this);
    this.nest.bird = this.bird;
    this.shark = new Shark(this);
    this.birds.push(this.bird);
    this._map.addChild(this.bird,1000);
    
    this.seasons = new Seasons(this);
    
    Collectible.fillCache();
    
    if (this.chapter >1 ) {Island.generateWorld(this);}
    
    this.space.addCollisionHandler(FM.TAGS.BIRD, FM.TAGS.COLLECTIBLE, this.collect.bind(this), null, null, null);
    this.space.addCollisionHandler(FM.TAGS.BIRD, FM.TAGS.AREA, this.enterArea.bind(this), null, null, this.exitArea.bind(this));
    this.space.addCollisionHandler(FM.TAGS.LOOSEBIRD, FM.TAGS.BIRD, this.joinFlock.bind(this), null, null, null);
    this.space.addCollisionHandler(FM.TAGS.WINTER, FM.TAGS.BIRD, this.birdEnterWinter.bind(this), null, null, this.birdExitWinter.bind(this));
    this.space.addCollisionHandler(FM.TAGS.BIRD, FM.TAGS.OBSTACLE, this.birdEnterObstacle.bind(this), null, null, this.birdExitObstacle.bind(this));
    this.space.addCollisionHandler(FM.TAGS.BIRD, FM.TAGS.ENEMY, this.birdCollideEnemy.bind(this), null, null, null);
    
    

    
    this.scheduleUpdate();      

  },
  
  update: function (dt) {
    // Bound travel between collision checks after a slow frame.
    dt = Math.min(dt, 0.1);
    var steps = Math.ceil(dt * 60);
    for (var i = 0; i < steps; i++) this.space.step(dt / steps);
    // cc.Follow clears the Canvas dirty flag even with multiple updates
    // between draws. Keep the final camera transform until it is rendered.
    var size = cc.winSize;
    this._map.setPosition(
      cc.clampf(size.width/2 - this.bird.x, size.width - this.mapWidthPx, 0),
      cc.clampf(size.height/2 - this.bird.y, size.height - this.mapHeightPx, 0)
    );
  },
  
  randomPos: function (rect) {
    var boundaries = rect || this.mapRect;
    return cc.p(boundaries.width*FM.random(),boundaries.height*FM.random());
  },
  
  onExit: function () {
    this.space.removeCollisionHandler(FM.TAGS.BIRD,FM.TAGS.COLLECTIBLE);
    this.space.removeCollisionHandler(FM.TAGS.BIRD,FM.TAGS.AREA);
    this.space.removeCollisionHandler(FM.TAGS.LOOSEBIRD,FM.TAGS.BIRD);
    this.space.removeCollisionHandler(FM.TAGS.WINTER, FM.TAGS.BIRD);
    this.space.removeCollisionHandler(FM.TAGS.BIRD, FM.TAGS.OBSTACLE);
    this.space.removeCollisionHandler(FM.TAGS.BIRD, FM.TAGS.ENEMY);
    this._super();
  }
  
});