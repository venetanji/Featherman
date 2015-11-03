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
  
	onSuccess : function (product) {
    switch (product.name) {
    case "coin_package1":
      FM.COINS += 10;
      break;
    case "coin_package2":
      FM.COINS += 100;
      break;
    case "coin_package3": 
      FM.COINS += 1000;
      break;
    }
    cc.eventManager.dispatchCustomEvent("coin_update");
	},
  
	onFailure : function (product, msg) {
		//Purchase failed
		//msg is the error message
		cc.log("Purchase failed: " + product.name + " error: " + msg);
	},
  
	onCanceled : function (product) {
		//Purchase was canceled by user
		cc.log("Purchase canceled: " + product.name);
	},
	onRestored : function (product) {
		//Purchase restored
		cc.log("Restored: " + product.name);
	},
	onProductRequestSuccess : function (products) {
		//Returns you the data for all the iap products
		//You can get each item using following method
		for (var i = 0; i < products.length; i++) {
			cc.log("================");
			cc.log("name: " + products[i].name);
			cc.log("price: " + products[i].price);
			cc.log("================");
		}
	},
	onProductRequestFailure : function (msg) {
		//When product refresh request fails.
		cc.log("Failed to get products");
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



