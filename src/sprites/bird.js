var Bird = cc.Sprite.extend({
	moveAngle: 0,
	flapCooldown: 0,
	speed: 0,
	velocity: cp.v(0,0),
	maxSpeed: 250,
	flapPower: 40,
	flapMod: 1,
	baseDamping: 1,
	baseMass: 1,	
	inWinter: false,
	ctor: function(space, position, terrainStart) {
		this.terrainStart = this.terrainStart || terrainStart;
		this.currentAreas = {};
		this.outJoints = [];
		this.inJoints = [];
		this.areaTypes = {};
		this.space = space;
		this._super();
		this._ccs = ccs.load(res.Bird_json);
		this.addChild(this._ccs.node);
		this.timeline = this._ccs.action;
		this.runAction(this.timeline);
		this.baseMass = 1;
		this.damping = this.baseDamping;
		this.body = new cp.Body(this.baseMass, cp.momentForCircle(1, 0, 30, cp.v(0,0)));
		this.shape = new cp.CircleShape(this.body, 30, cp.v(0,0));
		this.shape.setCollisionType(FM.TAGS.BIRD);
		this.space.addBody(this.body);
		this.space.addShape(this.shape);
		this.stamina = 10;
		this.scheduleUpdate();
		this.body.p = cp.v(position.x, position.y);
		this.setState(SM.BIRD.SOARING);
		this.modifiers = {};
		this.chargeCooldown = 0;
		this.loose = false;

		this.tapListener = cc.EventListener.create({
			event: cc.EventListener.CUSTOM,
			eventName: "flock_stop",
			callback: this.receiveTap.bind(this),
		});    
		cc.eventManager.addListener(this.tapListener, this);
	},
	
	
	enterWinter: function () {
		this.modifiers.winter = {damping: 0.97};
		this.inWinter = true;
		this.applyModifiers();
	},
	
	exitWinter: function () {
		delete this.modifiers.winter;
		this.inWinter = false;
		this.applyModifiers();
	},
	
	setState: function (state) {
		if (state == this.state) {return};
		this.state = state;
		var bird = this;
		switch (state) {
		case SM.BIRD.LANDED:
			this.body.setMass(1000);
			this.body.setVel(cp.vzero);
			this.relaxJoints();
			this.chargeCooldown = 0;
			this.timeline.play("landinggeneral", false);
			break;
			
		case SM.BIRD.FLYING:
			this.body.setMass(1);
			this.activateJoints();
			break;
			
		case SM.BIRD.SOARING:
			this.body.setMass(1);
			//if (FM.STAMINA > 0) {this.activateJoints()};
			this.timeline.gotoFrameAndPause(11);
			break;
			
//		case SM.BIRD.WATERLANDING:
//			//this.relaxJoints();
//			this.timeline.play("sealandingbeforesit", false);
//			this.timeline.setLastFrameCallFunc(function () {
//				bird.setState(SM.BIRD.WATERFLOAT);
//				bird.timeline.clearLastFrameCallFunc();
//			})
//			break;
			
		case SM.BIRD.WATERFLOAT:
			this.body.setMass(10000);
			this.relaxJoints();
			//this.relaxJoints();
			this.timeline.play("sealandingsit", true);
			break; 
			
//		case SM.BIRD.WATERLEAVE:
//			this.timeline.play("sealandingaftersit", false);
//			this.timeline.setLastFrameCallFunc(function () {
//				bird.setState(SM.BIRD.FLYING);
//				bird.timeline.clearLastFrameCallFunc();
//			});
//			break;
			
		case SM.BIRD.HATCHING:
			this.timeline.play("hatchsit", true);
			break;
		default:
			break;
		}
	},
	
	updateState: function (dt) {
		switch (this.state) {
		case SM.BIRD.FLYING:
			if (!this.userInput || FM.STAMINA == 0) {this.setState(SM.BIRD.SOARING); break;}
			this.adjustRotation();
			this.flapCooldown -= dt;
			FM.SCORE += FM.FLY_SCORE_MOD*dt;
			if (this.flapCooldown <= 0 && this.canFlap) {
				this.receiveImpulse();
				this.flapCooldown = dt + (this.speed / (FM.MAXSPEED *3))*(1+cc.randomMinus1To1()*.2) ;
				this.timeline.setTimeSpeed(1 - cc.clampf((this.speed - 200)/400, -0.3, 0.5) );
			} else {
				this.steer(dt);
			}
			break;
		case SM.BIRD.SOARING:
			this.adjustRotation();
			if (this.userInput) {
				if (this.canFlap) {
					this.setState(SM.BIRD.FLYING);
					break;
				} else {
					this.steer(dt);
				}
			}
			
			if (this.speed < 130 && !this.jointPulling ) {
				this.land();
				this.updateStamina(dt); // update stamina to prevent dying on landing without energy
				break;
			}
			
			this.flapCooldown -= dt;

			break;
		case SM.BIRD.LANDED:
			if (this.userInput) {
				if (this.canFlap) {
					this.setState(SM.BIRD.SOARING);
					break;
				}
			}
			this.body.setVel(cp.vzero);
			this.updateStamina(dt);
			break;
		case SM.BIRD.WATERFLOAT:
			if (this.userInput) {
				if (this.canFlap) {
					this.setState(SM.BIRD.SOARING);
					break;
				}
			}
			if (this.currentArea("island")) {
				this.setState(SM.BIRD.LANDED)
			}
			this.updateStamina(dt);
			break;
		default:
			break;
		}
	},
	
	updateStamina: function (dt) {
		this.inWinter ? this.burnStamina(dt) : this.rigenStamina(dt);
	},
	
	rigenStamina: function (dt) {
		if (this.currentArea() && !this.loose) {
			if (this.chargeCooldown < 0){
				this.chargeCooldown = 0.15 / FM.AREA_STAMINA_MOD[this.currentArea().terrain];
				this.updateChargeEffect();
			} else {
				this.chargeCooldown -= dt
			}
		} 
	},
	
	updateChargeEffect: function () {
		if (FM.STAMINA >= FM.MAXSTAMINA) {return}
		var dest = cc.pAdd(cc.visibleRect.topLeft, cc.p(200,-60));
		var chargeEffect = new cc.ParticleSystem(res.Recharge_plist);
		chargeEffect.setPosition(this.getParent().convertToWorldSpace(this.getPosition()));
		chargeEffect.setPositionType(cc.ParticleSystem.TYPE_RELATIVE);
		this.getParent().getParent().addChild(chargeEffect,9000);

		var charge = Math.abs(this.chargeCooldown) * FM.AREA_STAMINA_MOD[this.currentArea().terrain]*this.stamina
		chargeEffect.runAction(cc.sequence(cc.moveTo(0.6, dest), cc.callFunc(function () {
			FM.STAMINA += charge; 
		}),cc.removeSelf()));
	},
	
	burnStamina: function (dt) {
		FM.STAMINA -= dt * FM.STAMINA_WINTER_BURN*this.stamina
	},
	
	isFlying: function () {
		return this.state == SM.BIRD.FLYING;
	},
	
	isSoaring: function () {
		return this.state == SM.BIRD.SOARING;
	},
	
	isConfused: function () {
		return this.state == SM.BIRD.CONFUSED;
	},
	
	isLanded: function () {
		return (this.state == SM.BIRD.LANDED) || (this.state == SM.BIRD.WATERFLOAT);
	},
  
  isWaterLanded: function () {
    return this.state == SM.BIRD.WATERFLOAT;
  },
	
	currentArea: function (type) {
		var type = type || "island";
		if (!this.areaTypes[type]) {return false};
		return this.areaTypes[type][this.areaTypes[type].length-1];
	},
	
	land: function () {
		this.flapCooldown = 0;
		this.moveAngle = 0;
		this.timeline.setTimeSpeed(1);
		//this.relaxJoints();
		this.body.setVel(cp.vzero);
		switch (this.currentTerrain()) {
			case FM.TERRAIN.SEA:
				if (FM.SOUND) {cc.audioEngine.playEffect(res.Float_mp3, false);}
				this.setState(SM.BIRD.WATERFLOAT);
				break;
			default:
				if (FM.SOUND) {cc.audioEngine.playEffect(res.Land_mp3, false);}
				this.setState(SM.BIRD.LANDED);
				break;			
		}
		// Followers may land on neighbouring tiles. Only the leader makes
		// route decisions, starts a nest or finishes a migration.
		if (!(this instanceof Player)) return;
		var island = this.currentArea();
		var cliff = this.currentArea("cliff");
		var store = this.currentArea("store");
		if (island) cc.eventManager.dispatchCustomEvent("bird_area_land", {bird:this, area:island});
		if (cliff) {
			cc.eventManager.dispatchCustomEvent("bird_area_land", {bird:this, area:cliff});
			cc.eventManager.dispatchCustomEvent("bird_cliff_land", {bird:this, area:cliff});
		}
		if (store) {
			if (FM.FLOCK >= FM.CURRENT_CHAPTER.FLOCK_GOAL) {
				cc.eventManager.dispatchCustomEvent("goal_reached");
			} else {
				cc.eventManager.dispatchCustomEvent("bird_area_land", {bird:this, area:store});
			}
		}
	},

	fly: function () {
		if (this.currentArea()) {
			cc.eventManager.dispatchCustomEvent("bird_area_leave", {bird: this, area: this.currentArea()})
		}
		switch (this.currentTerrain()) {
		case FM.TERRAIN.SEA:
			this.setState(SM.BIRD.WATERLEAVE);
			break;
		default:
			this.setState(SM.BIRD.FLYING);
			break;
		}
	},

	receiveTap: function () {
		if (!this.isLanded() && !this.isConfused() && this.state !== SM.BIRD.HATCHING) this.land();
	},
	
	receiveImpulse: function () {
		var v = this.currentImpulse();
		this.body.applyImpulse( v, cp.vzero);
		FM.STAMINA -= this.staminaUsage;
		FM.TOTAL_FLAPS++;
		if (FM.SOUND && this instanceof Player) {
			if(this.flapSound){cc.audioEngine.stopEffect(this.flapSound);}
			this.flapSound = cc.audioEngine.playEffect(res.Flap_mp3, false);}
		this.timeline.play("flapping", false);
	},
	
	currentImpulse: function () {
		return cc.pMult(this.velocity,(this.flapPower * this.flapMod + this.speed/3 ));
	},
	
	getStaminaUsage: function () {
		return (cc.pLength(this.currentImpulse()) * FM.STAMINA_FLAP_BURN);
	},
	
	steer: function (dt) {
		if (this.speed < 0.01) return;
		this.body.applyImpulse( cp.v.project(cc.pMult(this.velocity,20 * Math.min(dt * 60, 2)), cp.v.perp(cp.v.normalize(this.body.getVel()))), cp.vzero);
	},
	
	adjustRotation: function () {
		this.moveAngle = (90-cc.radiansToDegrees(cc.pToAngle(this.body.getVel())))%360;
	},
	
	applyModifiers: function () {
		var massMod = 1;
		var dampingMod = 1;

		for ( var mod in this.modifiers) {
			for ( var modType in this.modifiers[mod]) {
				switch (modType) {
				case "mass":
					massMod = massMod * this.modifiers[mod][modType];
					break;
				case "damping":
					dampingMod = dampingMod * this.modifiers[mod][modType];
					break;

				default:
					break;
				}
			}
		}
		if (!this.isLanded()) this.body.setMass(this.baseMass * massMod);
		this.damping = this.baseDamping * dampingMod;		
	},
	
	update: function (dt) {
		this.x = this.body.p.x;
		this.y = this.body.p.y;
		this.body.setVel(cp.v.mult(this.body.getVel(), Math.pow(this.damping, dt * 60)));
		this.velocity = FM.VELOCITY;
		this.speed = cp.v.len(this.body.getVel());
		this.userInput = cp.v.lengthsq(this.velocity) > 0.1 && !this.loose;
		this.staminaUsage = this.getStaminaUsage();
		this.enoughStamina = FM.STAMINA > this.staminaUsage;
		this.belowMaxSpeed = this.speed < FM.MAXSPEED;
		this.canFlap = this.enoughStamina && this.belowMaxSpeed;
		this.jointPulling = Math.abs(this.getJointsImpulse()) > 0.05;
		if (this.userInput && !this.enoughStamina) {
			FM.STAMINA = 0
		}
		
		this.updateState(dt);
		
		if (!this.rotating && this.moveAngle != this.getRotation() && !this.isConfused()) {
			var rotation = cc.rotateTo(dt,this.moveAngle, this.moveAngle);
			this.runAction(rotation);
			this.rotating = true;
		} else {
			this.rotating = false;
		}
	},
	
	hatch: function () {
		this.setState(SM.BIRD.HATCHING);
	},
	
	confuse: function () {
		if (this.isLanded() || this.isConfused() || this.state === SM.BIRD.HATCHING) return;
		if (FM.SOUND) {this.siren = cc.audioEngine.playEffect(res.Danger_mp3, false);}
		this.setState(SM.BIRD.CONFUSED);
		this.runAction(cc.sequence(
				cc.rotateBy(0.2, 360, 360),
				cc.rotateBy(0.2, 360, 360),
				cc.rotateBy(0.2, 360, 360),
				cc.callFunc(this.unconfuse, this)
				));
			
	},
	
	currentTerrain: function () {
		return this.currentArea() ? FM.AREA_TERRAIN[this.currentArea().terrain] : (this.terrainStart || FM.TERRAIN.SEA);
	},
	
	unconfuse: function () {
		if (this.isConfused()) this.land();
	},
	
	joinBird: function (bird) {
		this.shape.setCollisionType(FM.TAGS.BIRD);
		var joint = new cp.DampedSpring(this.body, bird.body, cp.vzero, cp.vzero, 100, 6, 0.9);
		this.space.addConstraint(joint);
		this.outJoints.push(joint);
		bird.inJoints.push(joint);
		this.loose = false;
		this.activateJoints();
		cc.eventManager.dispatchCustomEvent("flock_join");
	},
	
	setLoose: function () {
		this.shape.setCollisionType(FM.TAGS.LOOSEBIRD);
		this.loose = true;
	},
	
	relaxJoints: function () {
		for ( var bird in this.outJoints ) {
			this.outJoints[bird].stiffness = 0;
		}
	},
	
	activateJoints: function () {
		for ( var bird in this.outJoints ) {
			this.outJoints[bird].stiffness = 6;
		}
	},
	
	getJointsImpulse: function () {
		var impulse = 0
		for (var i = 0; i < this.inJoints.length; i++) {
			impulse += this.inJoints[i].getImpulse();
		}
		return impulse;
	}
	
});