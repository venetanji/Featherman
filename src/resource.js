var res = {
  Intro_json        : "res/intro.json",
  Chapter1_tmx      : "res/maps/chapter1.tmx",
  Chapter1_0        : "res/maps/maptiles/chapter1/chapter1_0.png",
  Chapter1_1        : "res/maps/maptiles/chapter1/chapter1_1.png",
  Lobby_json        : "res/lobby.json",
  InfoPage_json     : "res/introduction_page.json",
  SettingPop_json   : "res/setting-pop.json",
  Bird_json         : "res/bird.json",
  Featherman_json   : "res/featherman.json",
  Loading_json      : "res/loading.json",
  LevelSelect_json  : "res/level_select.json",
  Quest_json        : "res/featherman_quest.json",
  TutHand_json      : "res/hand.json",
  Mask1_png         : "#maps/maptiles/chapter1/mask1.png",
  Mask2_png         : "maps/maptiles/chapter1/mask2.png",
  PauseMenu_json    : "res/pause.json",
  ReviveMenu_json   : "res/revive.json",
  NoFeathers_json   : "res/no_feather.json",
  Victory_json      : "res/victory.json",
  Store_json        : "res/feather_store.json",
  Coinshop_json     : "res/coinshop.json",
  Coin_json         : "res/coin_rotating.json",
  Ui_json           : "res/ui.json",
  Vanilla_ttf       : "res/fonts/Vanilla.ttf",
  Rain_json         : "res/rain.json",
  Airplane_json     : "res/airplane.json",
  Typhoon_json      : "res/typhoon.json",
  Spaceship_json    : "res/spaceship.json",
  Storm_json        : "res/storm.json",
  Collectible_json  : "res/collectible.json",
  Collectible_plist : "res/spritesheets/collectibles/collectibles.plist",
  Collectible_png   : "res/spritesheets/collectibles/collectibles.png",
  Nest_plist        : "res/spritesheets/nest/nest.plist",
  Nest_png          : "res/spritesheets/nest/nest.png",
  Nest_json         : "res/nest.json",
  Winter_tile       : "res/maps/tilesets/winter512.png",
  WaterWave_png     : "#maps/tilesets/island/waterwave.png",
  FoodCollection_mp3: "res/sound/mp3/foodcollection.mp3",
  Continue_mp3      : "res/sound/mp3/continue.mp3",
  Sunday_mp3        : "res/sound/mp3/sunday.mp3",
  CoinCollection_mp3: "res/sound/mp3/coincollection.mp3",
  Nest_mp3          : "res/sound/mp3/nest_constructing.mp3",
  Babybird_mp3      : "res/sound/mp3/baby_birds.mp3",
  Danger_mp3        : "res/sound/mp3/danger.wav",
  Flap_mp3          : "res/sound/mp3/flap.wav",
  Float_mp3         : "res/sound/mp3/float.wav",
  Land_mp3          : "res/sound/mp3/land.wav",
  Siren_mp3         : "res/sound/mp3/siren.wav",
  Hit_mp3           : "res/sound/mp3/hit.wav",
  Wetland_plist     : "res/particles/particle_wetlandeffect.plist",
  Snow_plist        : "res/particles/snow.plist",
  Breeding_png      : "res/maps/tilesets/breeding.png",
  Wintering_png     : "res/maps/tilesets/wintering.png",
  IslandSP_plist    : "res/maps/tilesets/islands.plist",
  InGameUi_plist    : "res/spritesheets/inGameUi/inGameUi.plist",
  BirdSheet_png     : "res/spritesheets/bird/bird.png",
  InGameUi_png      : "res/spritesheets/inGameUi/inGameUi.png",
  Islands_png       : "res/maps/tilesets/islands.png",
  FMMove_plist      : "res/particles/featherman_move.plist",
  Recharge_plist    : "res/particles/particle_charge.plist",
  Collect_plist     : "res/particles/particle_collect.plist"
};


for (var i = 1; i < 9 ; i++) {
  res['Cliff_'+i] = "#maps/tilesets/cliffs/cliff"+i+".png";
}


var g_resources = [];
for (var i in res) {
    g_resources.push(res[i]);
}