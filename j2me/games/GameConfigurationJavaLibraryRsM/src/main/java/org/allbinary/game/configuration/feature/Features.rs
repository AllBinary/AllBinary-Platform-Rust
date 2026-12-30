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
// package org.allbinary.game.configuration.feature
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::configuration::event::GameFeatureEvent::GameFeatureEvent;
use crate::org::allbinary::game::configuration::event::GameFeatureEventHandler::GameFeatureEventHandler;
use crate::org::allbinary::logic::NullUtil::NullUtil;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::communication::log::PreLogUtil::PreLogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystem;
use crate::org::allbinary::logic::system::os::OperatingSystemFactory::OperatingSystemFactory;
use crate::org::allbinary::string::CommonLabels::CommonLabels;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use crate::java::lang::Exception::*;
use super::Feature::Feature;
use super::GameFeatureFactory::GameFeatureFactory;
use super::InputFeatureFactory::InputFeatureFactory;
use super::SensorFeatureFactory::SensorFeatureFactory;
use super::TouchFeatureFactory::TouchFeatureFactory;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct Features {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
    pub defaultList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of Features
impl crate::java::lang::JavaCycles::JavaTrace for Features {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.list, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.defaultList, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.list);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.defaultList);
    }
}

pub static mut Features_SINGLETON: std::cell::LazyCell<Option<Rc<RefCell<Box<dyn std::any::Any>>>>> = std::cell::LazyCell::new(|| ({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT.clone(); java_field }).clone());

impl Features {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<Features>>> {
        if match (&unsafe { Features_SINGLETON.clone() }, &({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            unsafe { *Features_SINGLETON = crate::java_into_object(Features::new()) };
        }
        return { let java_object = (unsafe { Features_SINGLETON.clone() }).clone(); java_object.as_ref().and_then(|object| { let boxed = object.borrow(); boxed.downcast_ref::<Option<Rc<RefCell<Features>>>>().expect("ClassCastException").clone() }) };
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            commonStrings: None,
            list: None,
            defaultList: None,
        };
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.list = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        this.defaultList = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        this.init();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    // throws Exception
    pub fn addDefault(&mut self, mut gameFeature: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>>) {
        self.add(gameFeature.clone());
        if !jcall!(self.defaultList).contains(crate::java::lang::JavaSelf::java_box_reference(gameFeature.clone())) {
            jcall!(self.defaultList).add(crate::java::lang::JavaSelf::java_box_reference(gameFeature.clone()));
        }
    }
    

    // throws Exception
    pub fn add(&mut self, mut gameFeature: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>>) {
        if !jcall!(self.list).contains(crate::java::lang::JavaSelf::java_box_reference(gameFeature.clone())) {
            { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(({ let java_field = jcall!(CommonLabels::getInstance()).START_LABEL.clone(); java_field }).clone()).append({ let java_argument = jcall!(gameFeature).toString(); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).ADD.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
            jcall!(self.list).add(crate::java::lang::JavaSelf::java_box_reference(gameFeature.clone()));
            jcall!(GameFeatureEventHandler::getInstance()).fireEvent(GameFeatureEvent::new(crate::java_into_object(gameFeature.clone()), { let java_argument = jcall!(gameFeature).toString(); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>));
        }
    }
    

    // throws Exception
    pub fn removeDefault(&mut self, mut gameFeature: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>>) {
        { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(({ let java_field = jcall!(CommonLabels::getInstance()).START_LABEL.clone(); java_field }).clone()).append({ let java_argument = jcall!(gameFeature).toString(); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("removeDefault"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        self.remove(gameFeature.clone());
        jcall!(self.defaultList).remove(crate::java::lang::JavaSelf::java_box_reference(gameFeature.clone()));
    }
    

    // throws Exception
    pub fn remove(&mut self, mut gameFeature: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>>) {
        if jcall!(self.list).contains(crate::java::lang::JavaSelf::java_box_reference(gameFeature.clone())) {
            jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).REMOVE.clone(); java_field }).clone());
            jcall!(self.list).remove(crate::java::lang::JavaSelf::java_box_reference(gameFeature.clone()));
            jcall!(GameFeatureEventHandler::getInstance()).fireEvent(GameFeatureEvent::new(crate::java_into_object(gameFeature.clone()), { let java_argument = jcall!(gameFeature).toString(); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>));
        }
    }
    

    pub fn init(&mut self) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut gameFeatureFactory: Option<Rc<RefCell<GameFeatureFactory>>> = GameFeatureFactory::getInstance();
            let mut inputFeatureFactory: Option<Rc<RefCell<InputFeatureFactory>>> = InputFeatureFactory::getInstance();
            let mut sensorFeatureFactory: Option<Rc<RefCell<SensorFeatureFactory>>> = SensorFeatureFactory::getInstance();
            let mut touchFeatureFactory: Option<Rc<RefCell<TouchFeatureFactory>>> = TouchFeatureFactory::getInstance();
            { let java_arguments = (({ let java_field = jcall!(gameFeatureFactory).ARTIFICIAL_INTELLEGENCE_PROCESSOR.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>),); self.addDefault(java_arguments.0) };
            { let java_arguments = (({ let java_field = jcall!(gameFeatureFactory).COLLIDABLE_INTERFACE_LAYER_PROCESSOR.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>),); self.addDefault(java_arguments.0) };
            { let java_arguments = (({ let java_field = jcall!(gameFeatureFactory).GAME_INPUT_LAYER_PROCESSOR.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>),); self.addDefault(java_arguments.0) };
            { let java_arguments = (({ let java_field = jcall!(gameFeatureFactory).TICKABLE_LAYER_PROCESSOR.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>),); self.addDefault(java_arguments.0) };
            { let java_arguments = (({ let java_field = jcall!(inputFeatureFactory).MULTI_KEY_PRESS.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>),); self.addDefault(java_arguments.0) };
            { let java_arguments = (({ let java_field = jcall!(inputFeatureFactory).REMOVE_DUPLICATE_KEY_PRESSES.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>),); self.addDefault(java_arguments.0) };
            { let java_arguments = (({ let java_field = jcall!(gameFeatureFactory).SCREEN_SHAKE.clone(); java_field }).clone(),); self.addDefault(java_arguments.0) };
            { let java_arguments = (({ let java_field = jcall!(gameFeatureFactory).POST_IMAGE_LOADING_MODIFICATION.clone(); java_field }).clone(),); self.addDefault(java_arguments.0) };
            let mut operatingSystemInterface: Option<Rc<RefCell<dyn crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystemDyn>>> = jcall!(OperatingSystemFactory::getInstance()).getOperatingSystemInstance();
            if jcall!(operatingSystemInterface).as_GenericOperatingSystem_mut().isOverScan() {
                { let java_arguments = (({ let java_field = jcall!(sensorFeatureFactory).NO_ORIENTATION.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>),); self.addDefault(java_arguments.0) };
                { let java_arguments = (({ let java_field = jcall!(touchFeatureFactory).HIDE_SCREEN_BUTTONS.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>),); self.addDefault(java_arguments.0) };
            } else {
                { let java_arguments = (({ let java_field = jcall!(sensorFeatureFactory).ORIENTATION_SENSORS.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>),); self.addDefault(java_arguments.0) };
                { let java_arguments = (({ let java_field = jcall!(touchFeatureFactory).AUTO_HIDE_SHOW_SCREEN_BUTTONS.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>),); self.addDefault(java_arguments.0) };
            }
            { let java_arguments = (({ let java_field = jcall!(touchFeatureFactory).TOUCH_ENABLED.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>),); self.addDefault(java_arguments.0) };
            { let java_arguments = (({ let java_field = jcall!(MainFeatureFactory::MainFeatureFactory::getInstance()).FULL_SCREEN.clone(); java_field }).clone(),); self.addDefault(java_arguments.0) };
            { let java_arguments = (({ let java_field = jcall!(MainFeatureFactory::MainFeatureFactory::getInstance()).LOAD_ONDEMAND.clone(); java_field }).clone(),); self.addDefault(java_arguments.0) };
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            PreLogUtil::putOE(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).INIT.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn isDefault(&mut self, mut gameFeature: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>>) -> bool {
        return jcall!(self.defaultList).contains(crate::java::lang::JavaSelf::java_box_reference(gameFeature.clone()));
    }
    

    pub fn isFeature(&mut self, mut gameFeature: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>>) -> bool {
        return jcall!(self.list).contains(crate::java::lang::JavaSelf::java_box_reference(gameFeature.clone()));
    }
    

    // throws Exception
    pub fn toggle(&mut self, mut gameFeature: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>>) {
        if self.isFeature(gameFeature.clone()) {
            self.remove(gameFeature.clone());
        } else {
            self.add(gameFeature.clone());
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " Features ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            commonStrings: None,
            list: None,
            defaultList: None,
        }
    }
}

