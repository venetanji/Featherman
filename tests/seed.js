// Start the fixed-step simulation immediately after scene construction, before
// any wall-clock flight updates. Keep the intro, lobby and transitions live.
(() => {
    let seed=414;
    FM.random=()=>((seed=Math.imul(seed,1664525)+1013904223>>>0)/4294967296);
    const scheduler=cc.director.getScheduler();
    const update=scheduler.update;
    scheduler.update=function () { update.call(this,1/60); };
    const listener=cc.eventManager.addCustomListener(cc.Director.EVENT_AFTER_UPDATE,()=>{
        if (cc.director.getRunningScene().script) {
            cc.eventManager.removeListener(listener);
            scheduler.update=update;
            cc.director.pause();
        }
    });
})();
