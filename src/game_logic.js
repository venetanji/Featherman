var FM = FM || {};
var SM = SM || {};

// Keep simulation randomness independent of particles and rendering.
FM.random = Math.random;
FM.randomSigned = function () { return 2 * FM.random() - 1; };

FM.STAMINA     = 10;
FM.MAXSTAMINA    = 10;
FM.MAXSPEED = 250;
FM.FEATHER_COUNT = 3;
FM.COINS         = 10;
FM.FLOCK     = 0;
FM.SEASON        = 1;
FM.SEASON_SPEED  = 80;
FM.SEASON_SPEEDUP = 0.02;
FM.STAMINA_RIGENERATION = 0;
FM.STAMINA_WINTER_BURN = 0.05;
FM.SEASON_GRACE = 1000;
FM.COLLECTIBLE_LIFESPAN = 4;
FM.COLLECTIBLE_STAMINA_RECHARGE_DEFAULT =  0.4;
FM.COLLECTIBLE_STAMINA_RECHARGE = FM.COLLECTIBLE_STAMINA_RECHARGE_DEFAULT; //percentage of maxstamina
FM.FLOCK_COLLECTIBLE_MOD = 0.02;
FM.STICKS_PER_SEASON = 6;
FM.COINS_PER_SEASON = 7;
FM.STICKS_FOR_NEST = 3;
FM.HAS_NEST = false;
FM.AVAILABLE_FEATHERS = 0;
FM.SCORE = 0;
FM.FLY_SCORE_MOD = 0.01;
FM.STICK_POINTS = 10;
FM.COLLECTIBLE_POINTS = 50;
FM.FEATHER_POINTS = 100;
FM.SEASONS_PASSED = 0;
//FLY modifiers

FM.STAMINA_FLAP_BURN = 0.005;
FM.STAMINA_FLY_BURN_RATE = 3;
FM.FAT_FLY_BURN_RATE = 50;

FM.GAME_PAUSED = false;
FM.SHOW_TUTORIAL_ON_START = true;

FM.FLY_SPEED_DEFAULT = 400;
FM.FLY_SPEED = FM.FLY_SPEED_DEFAULT;
FM.FLY_SPEED_BASE = FM.FLY_SPEED_DEFAULT;
FM.FLY_SPEED_MODS = [];
FM.FLY_SPEED_RAIN_SLOWDOWN = 0.6;
FM.FLY_SPEED_NOSTAMINA = 0.5;


FM.reset = function () {
  FM.VELOCITY = cc.p(0,0);
  FM.GAME_PAUSED = false;
  FM.SEASONS_PASSED = 0;
  FM.HATCHED = false;
  FM.COINS = 10;
  FM.MAXSPEED = 250;
  FM.SCORE = 0;
  FM.FLOCK_GROWTH = 0;
  FM.HAS_NEST = false;
  FM.STICKS = 0;
  FM.FEATHER_COUNT = 3;
  FM.MAXSTAMINA = 20;
  FM.STAMINA = FM.MAXSTAMINA;
  FM.FLOCK = FM.CURRENT_CHAPTER.FLOCK_START;
  FM.SEASON_SPEED = FM.CURRENT_CHAPTER.SEASON_SPEED
  FM.STAMINA_BURN = 0;
  FM.STAMINA_RIGENERATION = 0;
  FM.GAMEOVER = false;
  FM.SEASON = 1;
  FM.FLY_SPEED = FM.FLY_SPEED_DEFAULT;
  FM.FLY_SPEED_BASE = FM.FLY_SPEED_DEFAULT;
  FM.WINTERSPEED = FM.SEASON_SPEED;
  FM.SUMMERSPEED = FM.SEASON_SPEED;
  FM.COLLECTIBLE_STAMINA_RECHARGE = FM.COLLECTIBLE_STAMINA_RECHARGE_DEFAULT;
  FM.TOTAL_FLAPS = 0;
};


FM.SOUND = true;
FM.GUIDE = true;
try {
  FM.SOUND = localStorage.getItem("featherman.sound") !== "off";
  FM.GUIDE = localStorage.getItem("featherman.guide") !== "off";
} catch (_) { /* Private browsing can disable storage. */ }

FM.COLLECTABLE_TYPES = {
    ocean: ["fish","crab"],
    mountain: ["insect"],
    forest: ["insect"],
    wetland: ["shrimp","crab"],
    city: ["feather"],
}

FM.COLLECTIBLE_ANIMATION = {
    circle: 50,
    crab: 29,
    feather: 32,
    fish: 31,
    insect: 31,
    shrimp: 30
}

SM.BIRD = {
    FLYING: 0,
    LANDING: 1,
    LANDED: 2,
    WATERLANDING: 3,
    WATERFLOAT: 4,
    WATERLEAVE: 5,
    HATCHING: 6,
    DONEHATCHING: 7,
    CONFUSED: 8,
    CHARGING: 9,
    STARVING: 10,
    SOARING: 11
};


FM.TERRAIN = {
  OCEAN: 0,
  MOUNTAIN: 1,
  FOREST: 2,
  WETLAND: 3,
  CITY: 4,
  SEA: 5,
  BREEDING: 6,
  WINTERING: 7
};

FM.AREA_TERRAIN = {
    ocean: FM.TERRAIN.OCEAN,
    mountain: FM.TERRAIN.MOUNTAIN,
    forest: FM.TERRAIN.FOREST,
    wetland: FM.TERRAIN.WETLAND,
    city: FM.TERRAIN.CITY,
    breeding: FM.TERRAIN.BREEDING,
    wintering: FM.TERRAIN.WINTERING,
    nest: FM.TERRAIN.BREEDING,
}

FM.AREA_STAMINA_MOD = {
    ocean: 0.08,
    mountain: 0.12,
    forest: 0.12,
    wetland: 0.25,
    city: 0.05,
    breeding: 0.5,
    wintering: 0.5
}

FM.TAGS = {
    BIRD: 0,
    COLLECTIBLE: 1,
    OBSTACLE: 2,
    AREA: 3,
    LOOSEBIRD: 4,
    WINTER: 5,
    BOUNDARIES: 6,
    ENEMY: 7
}

FM.CURRENT_TERRAIN = FM.BREEDING;

FM.CURRENT_CHAPTER = 0;

FM.CHAPTERS = [
               {   // CHAPTER 1
                 N: 1,
                 HEIGHT: 4096,
                 WIDTH: 2048,
                 START: cc.p(900,550),
                 FLOCK_START: 1,
                 FLOCK_GOAL: 5,
                 SEASON_SPEED: 80,
                 EGGS_PER_BATCH: 1,
                 OBSTACLES: {
                   RAIN: 3,
                   STORM: 0,
                   TYPHOON: 0,
                   SPACESHIP: 0,
                   AIRPLANE: 0
                   
                 },
                   QUESTS: ["Tut1"]
                    
               },
               {   // CHAPTER 2
                 N: 2,
                 HEIGHT:8192,
                 WIDTH: 4096,
                 START: cc.p(900,350),
                 FLOCK_START: 1,
                 FLOCK_GOAL: 10,
                 EGGS_PER_BATCH: 1,
                 SEASON_SPEED: 120,
                 OBSTACLES: {
                   RAIN: 3,
                   STORM: 1,
                   TYPHOON: 1,
                   SPACESHIP: 0,
                   AIRPLANE: 0

                 },
                 QUESTS: ["Tut2"]
               },
               {   // CHAPTER 3
                 N: 3,
                 HEIGHT:16384,
                 WIDTH: 4096,
                 START: cc.p(900,350),
                 SEASON_SPEED: 180,
                 FLOCK_START: 1,
                 EGGS_PER_BATCH: 2,
                 FLOCK_GOAL: 15,
                 OBSTACLES: {
                   RAIN: 2,
                   STORM: 1,
                   TYPHOON: 2,
                   SPACESHIP: 0,
                   AIRPLANE: 2
                 }
               },
               {   // CHAPTER 4
                 N: 4,
                 HEIGHT:16384,
                 WIDTH: 8192,
                 START: cc.p(900,350),
                 SEASON_SPEED: 220,
                 EGGS_PER_BATCH: 3,
                 FLOCK_START: 1,
                 FLOCK_GOAL: 20,
                 OBSTACLES: {
                   RAIN: 1,
                   STORM: 2,
                   TYPHOON: 2,
                   SPACESHIP: 1,
                   AIRPLANE: 4
                 }
               }
];


FM.ISLAND_SETS = [{
  
  N: 1,
  ISLANDS: 2,
  TERRAINS: ["c","f","w","m"]

  },{
  
  N: 2,
  ISLANDS: 6,
  TERRAINS: ["c","f","w","m"]
  
  },{
    
  N: 3,
  ISLANDS: 2,
  TERRAINS: ["c","f","w","m"] 
  
  },{
  
  N: 4,
  ISLANDS: 3,
  TERRAINS: ["c","f","w","m"]
  
  },{

  N: 5,
  ISLANDS: 2,
  TERRAINS: ["c","f"]
  
  },{

  N: 6,
  ISLANDS: 2,
  TERRAINS: ["w","m"] 
  
}]

FM.ISLAND_TERRAIN_CODE = {w: "wetland", c: "city", m: "mountain", f: "forest"}