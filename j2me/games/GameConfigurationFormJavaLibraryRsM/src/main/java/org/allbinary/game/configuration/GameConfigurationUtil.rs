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
use crate::javax::microedition::lcdui::Item::Item;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::math::SmallIntegerSingletonFactory::SmallIntegerSingletonFactory;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Exception::*;
use super::GameConfigurationSingleton::GameConfigurationSingleton;
use super::GameConfiguration::GameConfiguration;
use super::GameOptionsForm::GameOptionsForm;
use super::GameConfigurationGauge::GameConfigurationGauge;
use super::GameConfigurationCentral::GameConfigurationCentral;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct GameConfigurationUtil {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub GAUGE_UPDATE: String,
    pub FROM: String,
    pub TO: String,
    pub COMPETITION_VALUE: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of GameConfigurationUtil
impl crate::java::lang::JavaCycles::JavaTrace for GameConfigurationUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
    }
}

pub static GameConfigurationUtil_instance: crate::JavaStatic<Option<Rc<RefCell<GameConfigurationUtil>>>> = crate::JavaStatic::new(|| GameConfigurationUtil::new());

impl GameConfigurationUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            commonStrings: None,
            GAUGE_UPDATE: String::new(),
            FROM: String::new(),
            TO: String::new(),
            COMPETITION_VALUE: 0,
        };
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.GAUGE_UPDATE = String::from("Gauge Update: ");
        this.FROM = String::from(" from: ");
        this.TO = String::from(" to: ");
        this.COMPETITION_VALUE = 1;
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<GameConfigurationUtil>>> {
        return GameConfigurationUtil_instance.with(Clone::clone).clone();
    }
    

    // throws Exception
    pub fn change(&mut self, mut gameOptionsForm: Option<Rc<RefCell<GameOptionsForm>>>, mut gauge: Option<Rc<RefCell<GameConfigurationGauge>>>) {
        self.update(gauge.clone());
        let mut gameConfigurationSingleton: Option<Rc<RefCell<GameConfigurationSingleton>>> = GameConfigurationSingleton::getInstance();
        let mut gameConfiguration: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>> = jcall!(gameConfigurationSingleton).getInstanceByName({ let java_argument = jcall!(gauge).getLabel(); java_argument });
        self.updateChallange(gameOptionsForm.clone(), gameConfiguration.clone());
    }
    

    // throws Exception
    pub fn update(&mut self, mut gauge: Option<Rc<RefCell<GameConfigurationGauge>>>) {
        let mut gameConfigurationSingleton: Option<Rc<RefCell<GameConfigurationSingleton>>> = GameConfigurationSingleton::getInstance();
        let mut gameConfiguration: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>> = jcall!(gameConfigurationSingleton).getInstanceByName({ let java_argument = jcall!(gauge).getLabel(); java_argument });
        let mut smallIntegerSingletonFactory: Option<Rc<RefCell<SmallIntegerSingletonFactory>>> = SmallIntegerSingletonFactory::getInstance();
        let mut value: Option<i32> = jcall!(smallIntegerSingletonFactory).getAt(({ let java_value = jcall!(gauge).getValue(); java_value }) + ((jcall!(gameConfiguration).getMinValue()).unwrap() as i32));
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        jcall!(stringBuffer).append(self.GAUGE_UPDATE.clone());
        jcall!(stringBuffer).append({ let java_argument = jcall!(gameConfiguration).getName(); java_argument });
        jcall!(stringBuffer).append(self.FROM.clone());
        jcall!(stringBuffer).appendint({ let java_argument = ((jcall!(gameConfiguration).getValue()).unwrap() as i32); java_argument });
        jcall!(stringBuffer).append(self.TO.clone());
        jcall!(stringBuffer).appendint(((value).unwrap() as i32));
        { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(stringBuffer).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).UPDATE.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        jcall!(gameConfiguration).setValue(value.clone());
    }
    

    // throws Exception
    pub fn setDefault(&mut self, mut gauge: Option<Rc<RefCell<GameConfigurationGauge>>>) {
        let mut gameConfigurationSingleton: Option<Rc<RefCell<GameConfigurationSingleton>>> = GameConfigurationSingleton::getInstance();
        let mut gameConfiguration: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>> = jcall!(gameConfigurationSingleton).getInstanceByName({ let java_argument = jcall!(gauge).getLabel(); java_argument });
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        jcall!(stringBuffer).append(String::from("Gauge Default: "));
        jcall!(stringBuffer).append({ let java_argument = jcall!(gameConfiguration).getName(); java_argument });
        jcall!(stringBuffer).append(self.TO.clone());
        jcall!(stringBuffer).appendint({ let java_argument = ((jcall!(gameConfiguration).getDefaultValue()).unwrap() as i32); java_argument });
        { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(stringBuffer).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("setDefault"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        jcall!(gauge).setValue(({ let java_value = ((jcall!(gameConfiguration).getDefaultValue()).unwrap() as i32); java_value }) - ((jcall!(gameConfiguration).getMinValue()).unwrap() as i32));
        { let java_receiver = gameConfiguration.clone(); let java_arguments = ({ let java_argument = jcall!(gameConfiguration).getDefaultValue(); java_argument },); jcall!(java_receiver).setValue(java_arguments.0); };
    }
    

    // throws Exception
    pub fn updateChallange(&mut self, mut gameOptionsForm: Option<Rc<RefCell<GameOptionsForm>>>, mut gameConfiguration: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>>) {
        let mut gameConfigurationSingleton: Option<Rc<RefCell<GameConfigurationSingleton>>> = GameConfigurationSingleton::getInstance();
        let mut gameConfigurationCentral: Option<Rc<RefCell<GameConfigurationCentral>>> = GameConfigurationCentral::getInstance();
        if match (&gameConfiguration, &({ let java_field = jcall!(gameConfigurationCentral).CHALLENGE_LEVEL.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("updateChallange"));
            { let java_receiver = ({ let java_field = jcall!(gameConfigurationCentral).COLLIDE_DAMAGE.clone(); java_field }).clone(); let java_arguments = ({ let java_argument = jcall!(gameConfiguration).getValue(); java_argument },); jcall!(java_receiver).setValue(java_arguments.0); };
            { let java_receiver = ({ let java_field = jcall!(gameConfigurationCentral).ATTACK_CHALLENGE_LEVEL.clone(); java_field }).clone(); let java_arguments = ({ let java_argument = jcall!(gameConfiguration).getValue(); java_argument },); jcall!(java_receiver).setValue(java_arguments.0); };
            { let java_receiver = ({ let java_field = jcall!(gameConfigurationCentral).DURABILITY_CHALLENGE_LEVEL.clone(); java_field }).clone(); let java_arguments = ({ let java_argument = jcall!(gameConfiguration).getValue(); java_argument },); jcall!(java_receiver).setValue(java_arguments.0); };
            { let java_receiver = ({ let java_field = jcall!(gameConfigurationCentral).SPEED_CHALLENGE_LEVEL.clone(); java_field }).clone(); let java_arguments = ({ let java_argument = jcall!(gameConfiguration).getValue(); java_argument },); jcall!(java_receiver).setValue(java_arguments.0); };
            let mut size: i32 = jcall!(gameOptionsForm).size();
            for index in (0..size) {
                let mut item: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Item::ItemDyn>>> = jcall!(gameOptionsForm).get(index.clone());
                if crate::java::lang::JavaSelf::java_interface_cast::<crate::org::allbinary::game::configuration::GameConfigurationGauge::GameConfigurationGauge, _>(&(item)).is_some() {
                    let mut gauge: Option<Rc<RefCell<GameConfigurationGauge>>> = (item).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<GameConfigurationGauge>() }, "ClassCastException: not a GameConfigurationGauge"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<GameConfigurationGauge>) } });
                    let mut name: String = jcall!(item).getLabel();
                    let mut nextGameConfiguration: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>> = jcall!(gameConfigurationSingleton).getInstanceByName(name.clone());
                    if match (&nextGameConfiguration, &({ let java_field = jcall!(gameConfigurationCentral).COLLIDE_DAMAGE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                        jcall!(gauge).setValue(({ let java_value = ((jcall!(({ let java_field = jcall!(gameConfigurationCentral).COLLIDE_DAMAGE.clone(); java_field })).getValue()).unwrap() as i32); java_value }) - ((jcall!(gameConfiguration).getMinValue()).unwrap() as i32));
                    } else if match (&nextGameConfiguration, &({ let java_field = jcall!(gameConfigurationCentral).DURABILITY_CHALLENGE_LEVEL.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                        jcall!(gauge).setValue(({ let java_value = ((jcall!(({ let java_field = jcall!(gameConfigurationCentral).DURABILITY_CHALLENGE_LEVEL.clone(); java_field })).getValue()).unwrap() as i32); java_value }) - ((jcall!(gameConfiguration).getMinValue()).unwrap() as i32));
                    } else if match (&nextGameConfiguration, &({ let java_field = jcall!(gameConfigurationCentral).ATTACK_CHALLENGE_LEVEL.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                        jcall!(gauge).setValue(({ let java_value = ((jcall!(({ let java_field = jcall!(gameConfigurationCentral).ATTACK_CHALLENGE_LEVEL.clone(); java_field })).getValue()).unwrap() as i32); java_value }) - ((jcall!(gameConfiguration).getMinValue()).unwrap() as i32));
                    } else if match (&nextGameConfiguration, &({ let java_field = jcall!(gameConfigurationCentral).SPEED_CHALLENGE_LEVEL.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                        jcall!(gauge).setValue(({ let java_value = ((jcall!(({ let java_field = jcall!(gameConfigurationCentral).SPEED_CHALLENGE_LEVEL.clone(); java_field })).getValue()).unwrap() as i32); java_value }) - ((jcall!(gameConfiguration).getMinValue()).unwrap() as i32));
                    }
                }
            }
        }
    }
    

    pub fn updateCompetitionValue(&mut self) {
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("updateCompetitionValue"));
        let mut gameConfigurationCentral: Option<Rc<RefCell<GameConfigurationCentral>>> = GameConfigurationCentral::getInstance();
        self.COMPETITION_VALUE = { let java_value = (({ let java_value = ({ let java_value = ({ let java_value = ((jcall!(({ let java_field = jcall!(gameConfigurationCentral).COLLIDE_DAMAGE.clone(); java_field })).getValue()).unwrap() as i32); java_value }) + ((jcall!(({ let java_field = jcall!(gameConfigurationCentral).ATTACK_CHALLENGE_LEVEL.clone(); java_field })).getValue()).unwrap() as i32); java_value }) + ((jcall!(({ let java_field = jcall!(gameConfigurationCentral).DURABILITY_CHALLENGE_LEVEL.clone(); java_field })).getValue()).unwrap() as i32); java_value }) + ((jcall!(({ let java_field = jcall!(gameConfigurationCentral).SPEED_CHALLENGE_LEVEL.clone(); java_field })).getValue()).unwrap() as i32)).clone(); java_value };
        self.COMPETITION_VALUE = (self.COMPETITION_VALUE >> 2);
    }
    

    pub fn getCompetitionValue(&mut self) -> i32 {
        return self.COMPETITION_VALUE.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " GameConfigurationUtil ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            commonStrings: None,
            GAUGE_UPDATE: String::new(),
            FROM: String::new(),
            TO: String::new(),
            COMPETITION_VALUE: 0,
        }
    }
}

