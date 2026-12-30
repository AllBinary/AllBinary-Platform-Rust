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
// package org.allbinary.game.configuration.event
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::configuration::feature::Feature::Feature;
use crate::org::allbinary::game::configuration::feature::Features::Features;
use crate::org::allbinary::game::configuration::feature::GameFeatureUtil::GameFeatureUtil;
use crate::org::allbinary::logic::communication::log::ForcedLogUtil::ForcedLogUtil;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObject;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use super::GameFeatureListenerInterface::GameFeatureListenerInterface;
use super::GameFeatureEvent::GameFeatureEvent;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BaseChangedGameFeatureListener {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub gameFeatureUtil: Option<Rc<RefCell<GameFeatureUtil>>>,
    pub list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
    pub changed: bool,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BaseChangedGameFeatureListener
impl crate::java::lang::JavaCycles::JavaTrace for BaseChangedGameFeatureListener {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameFeatureUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.list, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameFeatureUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.list);
    }
}

impl GameFeatureListenerInterface for BaseChangedGameFeatureListener {
    fn onGameFeatureChange(&mut self, mut gameFeatureEvent: Option<Rc<RefCell<GameFeatureEvent>>>) { Self::onGameFeatureChange(self, gameFeatureEvent) }
}
impl crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface for BaseChangedGameFeatureListener {
    fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { Self::onEvent(self, eventObject) }
}

impl BaseChangedGameFeatureListener {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            gameFeatureUtil: None,
            list: None,
            changed: false,
        };
        this.logUtil = LogUtil::getInstance();
        this.gameFeatureUtil = GameFeatureUtil::getInstance();
        this.list = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        this.changed = true;
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) {
        ForcedLogUtil::log(({ let java_field = jcall!(CommonStrings::getInstance()).NOT_IMPLEMENTED.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())));
    }
    

    pub fn onGameFeatureChange(&mut self, mut gameFeatureEvent: Option<Rc<RefCell<GameFeatureEvent>>>) {
        { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(({ let java_field = jcall!(self.gameFeatureUtil).GAME_FEATURE_CHANGED.clone(); java_field }).clone()).append({ let java_argument = jcall!(gameFeatureEvent).getWhatChanged(); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.gameFeatureUtil).ON_GAME_FEATURE_CHANGE.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        { let java_receiver = self.list.clone(); let java_arguments = (crate::java_into_object(jcall!(gameFeatureEvent).getGameOption()),); jcall!(java_receiver).add(java_arguments.0); };
        self.setChanged(true);
    }
    

    pub fn add(&mut self, mut gameFeature: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>>) {
        jcall!(self.list).add(crate::java::lang::JavaSelf::java_box_reference(gameFeature.clone()));
    }
    

    pub fn remove(&mut self, mut gameFeature: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>>) {
        jcall!(self.list).remove(crate::java::lang::JavaSelf::java_box_reference(gameFeature.clone()));
    }
    

    pub fn setChanged(&mut self, mut initialized: bool) {
        self.changed = initialized.clone();
        if !self.isChanged() {
            jcall!(self.list).clear();
        }
    }
    

    pub fn isChangedFeature(&mut self, mut gameFeature: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>>) -> bool {
        let mut isChanged: bool = jcall!(self.list).contains(crate::java::lang::JavaSelf::java_box_reference(gameFeature.clone()));
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        jcall!(stringBuffer).append(String::from("GameFeature: "));
        jcall!(stringBuffer).append({ let java_argument = jcall!(StringUtil::getInstance()).toString(crate::java_into_object(gameFeature.clone())); java_argument });
        jcall!(stringBuffer).append(String::from(" isFeature: "));
        jcall!(stringBuffer).appendboolean({ let java_argument = jcall!(Features::getInstance()).isFeature(gameFeature.clone()); java_argument });
        jcall!(stringBuffer).append(String::from(" isChanged: "));
        jcall!(stringBuffer).appendboolean(isChanged.clone());
        { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(stringBuffer).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("isChanged"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        return isChanged.clone();
    }
    

    pub fn isChanged(&mut self) -> bool {
        return self.changed.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn GameFeatureListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn GameFeatureListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::configuration::event::GameFeatureListenerInterface::GameFeatureListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " BaseChangedGameFeatureListener ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::configuration::event::BaseChangedGameFeatureListener::BaseChangedGameFeatureListenerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::configuration::event::BaseChangedGameFeatureListener::BaseChangedGameFeatureListenerDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            gameFeatureUtil: None,
            list: None,
            changed: false,
        }
    }
}
pub trait BaseChangedGameFeatureListenerDyn: std::any::Any {
    fn as_BaseChangedGameFeatureListener(&self) -> &BaseChangedGameFeatureListener;
    fn as_BaseChangedGameFeatureListener_mut(&mut self) -> &mut BaseChangedGameFeatureListener;
    fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { BaseChangedGameFeatureListener::onEvent(self.as_BaseChangedGameFeatureListener_mut(), eventObject) }
    fn onGameFeatureChange(&mut self, mut gameFeatureEvent: Option<Rc<RefCell<GameFeatureEvent>>>) { BaseChangedGameFeatureListener::onGameFeatureChange(self.as_BaseChangedGameFeatureListener_mut(), gameFeatureEvent) }
    fn add(&mut self, mut gameFeature: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>>) { BaseChangedGameFeatureListener::add(self.as_BaseChangedGameFeatureListener_mut(), gameFeature) }
    fn remove(&mut self, mut gameFeature: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>>) { BaseChangedGameFeatureListener::remove(self.as_BaseChangedGameFeatureListener_mut(), gameFeature) }
    fn setChanged(&mut self, mut initialized: bool) { BaseChangedGameFeatureListener::setChanged(self.as_BaseChangedGameFeatureListener_mut(), initialized) }
    fn isChangedFeature(&mut self, mut gameFeature: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>>) -> bool { BaseChangedGameFeatureListener::isChangedFeature(self.as_BaseChangedGameFeatureListener_mut(), gameFeature) }
    fn isChanged(&mut self) -> bool { BaseChangedGameFeatureListener::isChanged(self.as_BaseChangedGameFeatureListener_mut()) }
}
impl BaseChangedGameFeatureListenerDyn for BaseChangedGameFeatureListener {
    fn as_BaseChangedGameFeatureListener(&self) -> &BaseChangedGameFeatureListener { self }
    fn as_BaseChangedGameFeatureListener_mut(&mut self) -> &mut BaseChangedGameFeatureListener { self }
}


