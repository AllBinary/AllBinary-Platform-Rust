//
// AllBinary Open License Version 1
// Copyright (c) 2011 AllBinary
// 
// By agreeing to this license you and any business entity you represent are
// legally bound to the AllBinary Open License Version 1 legal agreement.
// 
// You may obtain the AllBinary Open License Version 1 legal agreement from
// AllBinary or the root directory of AllBinary's AllBinary Platform repository.
// 
// Created By: Travis Berthelot
//  
// Generated Code Do Not Modify
// package org.allbinary.game.configuration
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::configuration::persistance::GameConfigurationPersistanceSingleton::GameConfigurationPersistanceSingleton;
use crate::org::allbinary::game::configuration::persistance::KeyValuePersistance::KeyValuePersistance;
use crate::org::allbinary::logic::NullUtil::NullUtil;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::math::SmallIntegerSingletonFactory::SmallIntegerSingletonFactory;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::system::security::licensing::AbeClientInformationInterface::AbeClientInformationInterface;
use crate::org::allbinary::string::CommonSeps::CommonSeps;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::util::ABHashtable::ABHashtable;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::java::lang::Exception::*;
use super::GameConfiguration::GameConfiguration;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct GameConfigurationCentral {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub SCALE: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>>,
    pub ORIENTATION: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>>,
    pub SENSOR_UPDATE_RATE: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>>,
    pub VIBRATION: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>>,
    pub CHALLENGE_LEVEL: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>>,
    pub COLLIDE_DAMAGE: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>>,
    pub DURABILITY_CHALLENGE_LEVEL: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>>,
    pub SPEED_CHALLENGE_LEVEL: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>>,
    pub ATTACK_CHALLENGE_LEVEL: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>>,
    pub CONTROL_LEVEL: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>>,
    pub PLAYER_INPUT_WAIT: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>>,
    pub SPEED: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>>,
    pub SOUND_VOLUME: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>>,
    pub MAX_GAME_OBJECTS: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>>,
    pub MAX_LAYERS: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>>,
    pub gameControlFidelity: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of GameConfigurationCentral
impl crate::java::lang::JavaCycles::JavaTrace for GameConfigurationCentral {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SCALE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.ORIENTATION, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SENSOR_UPDATE_RATE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.VIBRATION, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.CHALLENGE_LEVEL, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.COLLIDE_DAMAGE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.DURABILITY_CHALLENGE_LEVEL, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SPEED_CHALLENGE_LEVEL, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.ATTACK_CHALLENGE_LEVEL, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.CONTROL_LEVEL, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.PLAYER_INPUT_WAIT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SPEED, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SOUND_VOLUME, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.MAX_GAME_OBJECTS, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.MAX_LAYERS, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SCALE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.ORIENTATION);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SENSOR_UPDATE_RATE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.VIBRATION);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.CHALLENGE_LEVEL);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.COLLIDE_DAMAGE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.DURABILITY_CHALLENGE_LEVEL);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SPEED_CHALLENGE_LEVEL);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.ATTACK_CHALLENGE_LEVEL);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.CONTROL_LEVEL);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.PLAYER_INPUT_WAIT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SPEED);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SOUND_VOLUME);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.MAX_GAME_OBJECTS);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.MAX_LAYERS);
    }
}

pub static mut GameConfigurationCentral_SINGLETON: std::cell::LazyCell<Option<Rc<RefCell<Box<dyn std::any::Any>>>>> = std::cell::LazyCell::new(|| ({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT.clone(); java_field }).clone());

impl GameConfigurationCentral {
    

    pub fn getInstance() -> Option<Rc<RefCell<GameConfigurationCentral>>> {
        if match (&unsafe { GameConfigurationCentral_SINGLETON.clone() }, &({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            unsafe { *GameConfigurationCentral_SINGLETON = crate::java_into_object(GameConfigurationCentral::new()) };
        }
        return { let java_object = (unsafe { GameConfigurationCentral_SINGLETON.clone() }).clone(); java_object.as_ref().and_then(|object| object.borrow().downcast_ref::<Option<Rc<RefCell<GameConfigurationCentral>>>>().expect("ClassCastException").clone()) };
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            SCALE: None,
            ORIENTATION: None,
            SENSOR_UPDATE_RATE: None,
            VIBRATION: None,
            CHALLENGE_LEVEL: None,
            COLLIDE_DAMAGE: None,
            DURABILITY_CHALLENGE_LEVEL: None,
            SPEED_CHALLENGE_LEVEL: None,
            ATTACK_CHALLENGE_LEVEL: None,
            CONTROL_LEVEL: None,
            PLAYER_INPUT_WAIT: None,
            SPEED: None,
            SOUND_VOLUME: None,
            MAX_GAME_OBJECTS: None,
            MAX_LAYERS: None,
            gameControlFidelity: 0,
        };
        this.logUtil = LogUtil::getInstance();
        this.gameControlFidelity = 36;
        let mut smallIntegerSingletonFactory: Option<Rc<RefCell<SmallIntegerSingletonFactory>>> = SmallIntegerSingletonFactory::getInstance();
        this.SCALE = { let java_value = (GameConfiguration::new(String::from("Scale"), { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(2); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(2); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(3); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>)).clone(); java_value };
        this.ORIENTATION = { let java_value = (GameConfiguration::new(String::from("Orientation"), { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(0); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(0); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(8); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>)).clone(); java_value };
        this.SENSOR_UPDATE_RATE = { let java_value = (GameConfiguration::new(String::from("Sensor Update Rate"), { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(0); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(0); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(3); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>)).clone(); java_value };
        this.VIBRATION = { let java_value = (GameConfiguration::new(String::from("Vibration"), { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(0); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(0); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(3); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>)).clone(); java_value };
        this.CHALLENGE_LEVEL = { let java_value = (GameConfiguration::new(String::from("Global Challenge Level"), { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(3); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(1); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(10); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>)).clone(); java_value };
        this.COLLIDE_DAMAGE = { let java_value = (GameConfiguration::new(String::from("Collide Damage Challenge Level"), { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(3); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(1); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(10); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>)).clone(); java_value };
        this.DURABILITY_CHALLENGE_LEVEL = { let java_value = (GameConfiguration::new(String::from("Enemy Durability Challenge Level"), { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(3); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(1); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(10); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>)).clone(); java_value };
        this.SPEED_CHALLENGE_LEVEL = { let java_value = (GameConfiguration::new(String::from("Enemy Speed Challenge Level"), { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(3); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(1); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(10); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>)).clone(); java_value };
        this.ATTACK_CHALLENGE_LEVEL = { let java_value = (GameConfiguration::new(String::from("Enemy Attack Challenge Level"), { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(3); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(1); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(10); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>)).clone(); java_value };
        this.CONTROL_LEVEL = { let java_value = (GameConfiguration::new(String::from("Control Fidelity"), { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(5); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(1); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(10); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>)).clone(); java_value };
        this.PLAYER_INPUT_WAIT = { let java_value = (GameConfiguration::new(String::from("Input Wait"), { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(5); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(1); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(10); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>)).clone(); java_value };
        this.SPEED = { let java_value = (GameConfiguration::new(String::from("Game Speed (Device Specific)"), { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(5); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(1); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(10); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>)).clone(); java_value };
        this.SOUND_VOLUME = { let java_value = (GameConfiguration::new(String::from("Sound Volume"), { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(6); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(0); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(10); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>)).clone(); java_value };
        this.MAX_GAME_OBJECTS = { let java_value = (GameConfiguration::new(String::from("Max Game Objects"), { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(20); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(1); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(50); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>)).clone(); java_value };
        this.MAX_LAYERS = { let java_value = (GameConfiguration::new(String::from("Max Layers"), { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(20); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(1); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(50); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>)).clone(); java_value };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn load(&mut self, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>) {
        let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut smallIntegerSingletonFactory: Option<Rc<RefCell<SmallIntegerSingletonFactory>>> = SmallIntegerSingletonFactory::getInstance();
            let mut keyValuePersistance: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::persistance::KeyValuePersistance::KeyValuePersistanceDyn>>> = GameConfigurationPersistanceSingleton::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::persistance::KeyValuePersistance::KeyValuePersistanceDyn>>);
            jcall!(keyValuePersistance).clear();
            jcall!(keyValuePersistance).loadAll(abeClientInformation.clone());
            let mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = jcall!(keyValuePersistance).getIds();
            if jcall!(list).size() > 0 {
                let mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> = jcall!(keyValuePersistance).get(0);
                let mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>> = crate::java_into_object((jcall!(self.SCALE).getName()).clone());
                let mut value: String = { let java_object = (jcall!(hashtable).get(anyType.clone())).clone(); java_object.map(|object| object.borrow().downcast_ref::<String>().cloned().expect("ClassCastException: not a String")).unwrap_or_default() };
                { let java_receiver = self.SCALE.clone(); let java_arguments = (jcall!(smallIntegerSingletonFactory).getAt({ let java_argument = ((Some((value.clone()).trim().parse::<i32>().expect("NumberFormatException"))).unwrap() as i32); java_argument }),); jcall!(java_receiver).setValue(java_arguments.0); };
            } else {
                jcall!(self.logUtil).putF(String::from("No Game Configuration To Load"), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).LOAD.clone(); java_field }).clone());
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).LOAD.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn setGameControlFidelity(&mut self, mut gameControlFidelity: i32) {
        self.gameControlFidelity = gameControlFidelity.clone();
    }
    

    pub fn getGameControlFidelity(&mut self) -> i32 {
        return self.gameControlFidelity.clone();
    }
    

    pub fn toString(&mut self) -> String {
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        let mut commonStrings: Option<Rc<RefCell<CommonSeps>>> = CommonSeps::getInstance();
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonStrings).COMMA_SEP.clone(); java_field }).clone());
        jcall!(stringBuffer).append(jcall!(self.SCALE).getName());
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonStrings).EQUALS.clone(); java_field }).clone());
        jcall!(stringBuffer).appendint({ let java_argument = ((jcall!(self.SCALE).getValue()).unwrap() as i32); java_argument });
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonStrings).COMMA_SEP.clone(); java_field }).clone());
        jcall!(stringBuffer).append(jcall!(self.ORIENTATION).getName());
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonStrings).EQUALS.clone(); java_field }).clone());
        jcall!(stringBuffer).appendint({ let java_argument = ((jcall!(self.ORIENTATION).getValue()).unwrap() as i32); java_argument });
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonStrings).COMMA_SEP.clone(); java_field }).clone());
        jcall!(stringBuffer).append(jcall!(self.SENSOR_UPDATE_RATE).getName());
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonStrings).EQUALS.clone(); java_field }).clone());
        jcall!(stringBuffer).appendint({ let java_argument = ((jcall!(self.SENSOR_UPDATE_RATE).getValue()).unwrap() as i32); java_argument });
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonStrings).COMMA_SEP.clone(); java_field }).clone());
        jcall!(stringBuffer).append(jcall!(self.VIBRATION).getName());
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonStrings).EQUALS.clone(); java_field }).clone());
        jcall!(stringBuffer).appendint({ let java_argument = ((jcall!(self.VIBRATION).getValue()).unwrap() as i32); java_argument });
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonStrings).COMMA_SEP.clone(); java_field }).clone());
        jcall!(stringBuffer).append(jcall!(self.CHALLENGE_LEVEL).getName());
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonStrings).EQUALS.clone(); java_field }).clone());
        jcall!(stringBuffer).appendint({ let java_argument = ((jcall!(self.CHALLENGE_LEVEL).getValue()).unwrap() as i32); java_argument });
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonStrings).COMMA_SEP.clone(); java_field }).clone());
        jcall!(stringBuffer).append(jcall!(self.COLLIDE_DAMAGE).getName());
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonStrings).EQUALS.clone(); java_field }).clone());
        jcall!(stringBuffer).appendint({ let java_argument = ((jcall!(self.COLLIDE_DAMAGE).getValue()).unwrap() as i32); java_argument });
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonStrings).COMMA_SEP.clone(); java_field }).clone());
        jcall!(stringBuffer).append(jcall!(self.DURABILITY_CHALLENGE_LEVEL).getName());
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonStrings).EQUALS.clone(); java_field }).clone());
        jcall!(stringBuffer).appendint({ let java_argument = ((jcall!(self.DURABILITY_CHALLENGE_LEVEL).getValue()).unwrap() as i32); java_argument });
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonStrings).COMMA_SEP.clone(); java_field }).clone());
        jcall!(stringBuffer).append(jcall!(self.SPEED_CHALLENGE_LEVEL).getName());
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonStrings).EQUALS.clone(); java_field }).clone());
        jcall!(stringBuffer).appendint({ let java_argument = ((jcall!(self.SPEED_CHALLENGE_LEVEL).getValue()).unwrap() as i32); java_argument });
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonStrings).COMMA_SEP.clone(); java_field }).clone());
        jcall!(stringBuffer).append(jcall!(self.ATTACK_CHALLENGE_LEVEL).getName());
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonStrings).EQUALS.clone(); java_field }).clone());
        jcall!(stringBuffer).appendint({ let java_argument = ((jcall!(self.ATTACK_CHALLENGE_LEVEL).getValue()).unwrap() as i32); java_argument });
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonStrings).COMMA_SEP.clone(); java_field }).clone());
        jcall!(stringBuffer).append(jcall!(self.CONTROL_LEVEL).getName());
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonStrings).EQUALS.clone(); java_field }).clone());
        jcall!(stringBuffer).appendint({ let java_argument = ((jcall!(self.CONTROL_LEVEL).getValue()).unwrap() as i32); java_argument });
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonStrings).COMMA_SEP.clone(); java_field }).clone());
        jcall!(stringBuffer).append(jcall!(self.SPEED).getName());
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonStrings).EQUALS.clone(); java_field }).clone());
        jcall!(stringBuffer).appendint({ let java_argument = ((jcall!(self.SPEED).getValue()).unwrap() as i32); java_argument });
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonStrings).COMMA_SEP.clone(); java_field }).clone());
        jcall!(stringBuffer).append(jcall!(self.MAX_GAME_OBJECTS).getName());
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonStrings).EQUALS.clone(); java_field }).clone());
        jcall!(stringBuffer).appendint({ let java_argument = ((jcall!(self.MAX_GAME_OBJECTS).getValue()).unwrap() as i32); java_argument });
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonStrings).COMMA_SEP.clone(); java_field }).clone());
        jcall!(stringBuffer).append(jcall!(self.MAX_LAYERS).getName());
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonStrings).EQUALS.clone(); java_field }).clone());
        jcall!(stringBuffer).appendint({ let java_argument = ((jcall!(self.MAX_LAYERS).getValue()).unwrap() as i32); java_argument });
        return jcall!(stringBuffer).toString();
    }
}

