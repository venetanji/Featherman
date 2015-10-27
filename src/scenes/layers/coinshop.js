var CoinShop = cc.Layer.extend({
	ctor: function (world) {
		this._super();
		this.world = world;
		this._ccs = ccs.load(res.Coinshop_json);
		this.rootNode = this._ccs.node;
		this.timeline = this._ccs.action;
		this.rootNode.runAction(this.timeline);
		this.timeline.gotoFrameAndPause(0);
		this.setPosition(cc.visibleRect.center);
		this.addChild(this.rootNode, 6500);
		this.rootNode.setVisible(false);
		this.purchase1 = this.rootNode.getChildByName("coin-shop").getChildByName("coin_package1");
		this.purchase2 = this.rootNode.getChildByName("coin-shop").getChildByName("coin_package2");
		this.purchase3 = this.rootNode.getChildByName("coin-shop").getChildByName("coin_package3");

		this.rootNode.getChildByName("coin-shop").getChildByName("close").addTouchEventListener(function (button,event) {
			if (event == 0) {
				this.hide();
			}
		}, this);
				
		for (i= 1; i < 4; i++) {
			this["purchase"+i].addTouchEventListener(function (button,event) {
				if (event == 0) {
					sdkbox.IAP.purchase(button.name);
					sdkbox.IAP.refresh();
				}
			}, this);
		}

	},

	show: function () {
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



