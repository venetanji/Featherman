var WorldMapLayer = cc.Layer.extend({
  updateFilteredDelta: 0,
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
    this.sc.addShapesWithFile("res/maps/tilesets/tileshapes.plist");
    
    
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
      var gradient1height = cc.random0To1()*512+300;
      var gradient2height = cc.random0To1()*512+400;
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
    if (this.bird.isWaterLanded()){this.shark.attack()};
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
    this.shark = new Shark(this);
    this.birds.push(this.bird);
    this._map.addChild(this.bird,1000);
    
    this.seasons = new Seasons(this);
    
    Collectible.fillCache();
    
    if (this.chapter >1 ) {Island.generateWorld(this);}
    
    for (var i = 0; i < this.areas.length; i++) {
      var area  = this.areas[i];
      var spawnPoint = cc.p(area);
      area.body = new cp.StaticBody();
      area.body.p = cc.p(area.x,area.y);
      var verts = [];
      for (var j = 0; j < area.points.length; j++) {
        verts.push(area.points[j].x);
        verts.push(-area.points[j].y);
      }
      area.shape = cp.PolyShape(area.body, verts, cp.vzero);
      area.centroid = cc.pAdd(cp.centroidForPoly(verts), spawnPoint);
      area.shape.setCollisionType(FM.TAGS.AREA);
      area.shape.setSensor(true);
      this.space.addStaticShape(area.shape);

      if (area.type == "wetland") {
        var particle = cc.ParticleSystem(res.Wetland_plist);
        particle.setPositionType(cc.ParticleSystem.TYPE_RELATIVE);
        particle.setPosition(area.centroid);
        this._map.addChild(particle,1000);
        particle.resetSystem();
      }
      
      if (FM.COLLECTABLE_TYPES[area.type]) {
        var collectible = new Collectible(FM.COLLECTABLE_TYPES[area.type],area.centroid,this);
        this.collectibles.push(collectible);
        this._map.addChild(collectible, 1500);        
      }
    }
    

    this.space.addCollisionHandler(FM.TAGS.BIRD, FM.TAGS.COLLECTIBLE, this.collect.bind(this), null, null, null);
    this.space.addCollisionHandler(FM.TAGS.BIRD, FM.TAGS.AREA, this.enterArea.bind(this), null, null, this.exitArea.bind(this));
    this.space.addCollisionHandler(FM.TAGS.LOOSEBIRD, FM.TAGS.BIRD, this.joinFlock.bind(this), null, null, null);
    this.space.addCollisionHandler(FM.TAGS.WINTER, FM.TAGS.BIRD, this.birdEnterWinter.bind(this), null, null, this.birdExitWinter.bind(this));
    this.space.addCollisionHandler(FM.TAGS.BIRD, FM.TAGS.OBSTACLE, this.birdEnterObstacle.bind(this), null, null, this.birdExitObstacle.bind(this));
    this.space.addCollisionHandler(FM.TAGS.BIRD, FM.TAGS.ENEMY, this.birdCollideEnemy.bind(this), null, null, null);
    
    
    this._map.runAction(cc.follow(this.bird,cc.rect(0,0,this.mapWidthPx,this.mapHeightPx)));
    
    this.scheduleUpdate();      

  },
  
  update: function (dt) {
    this.updateFilteredDelta = dt*0.15 + 0.85*this.updateFilteredDelta;
    this.space.step(this.updateFilteredDelta);
  },
  
  randomPos: function (rect) {
    var boundaries = rect || this.mapRect;
    return cc.p(boundaries.width*cc.random0To1(),boundaries.height*cc.random0To1());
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