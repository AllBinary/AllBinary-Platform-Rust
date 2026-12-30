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
// package org.allbinary.game.input
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::configuration::feature::Features::Features;
use crate::org::allbinary::game::configuration::feature::InputFeatureFactory::InputFeatureFactory;
use crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct GameInput {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub gameKeyEventList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
    pub removalGameKeyEventList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
    pub isRemoveDuplicateKeyPresses: bool,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of GameInput
impl crate::java::lang::JavaCycles::JavaTrace for GameInput {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameKeyEventList, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.removalGameKeyEventList, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameKeyEventList);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.removalGameKeyEventList);
    }
}


impl GameInput {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut gameKeyEventList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>, mut removalGameKeyEventList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) -> Self {
        let mut this = Self {
            logUtil: None,
            commonStrings: None,
            gameKeyEventList: None,
            removalGameKeyEventList: None,
            isRemoveDuplicateKeyPresses: false,
        };
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.gameKeyEventList = gameKeyEventList.clone();
        this.removalGameKeyEventList = removalGameKeyEventList.clone();
        this.isRemoveDuplicateKeyPresses = { let java_value = (jcall!(Features::getInstance()).isFeature(({ let java_field = jcall!(InputFeatureFactory::getInstance()).REMOVE_DUPLICATE_KEY_PRESSES.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>))).clone(); java_value };
        this
    }

    pub fn new(mut gameKeyEventList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>, mut removalGameKeyEventList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(gameKeyEventList, removalGameKeyEventList)))))
    }
    

    // synchronized
    pub fn add(&mut self, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) {
        if self.isRemoveDuplicateKeyPresses && jcall!(self.gameKeyEventList).contains(crate::java::lang::JavaSelf::java_box_reference(gameKeyEvent.clone())) {
            return;
        }
        if !crate::java::lang::JavaSelf::java_is_null(&(gameKeyEvent)) {
            jcall!(self.gameKeyEventList).add(crate::java::lang::JavaSelf::java_box_reference(gameKeyEvent.clone()));
        } else {
            jcall!(self.logUtil).putF(String::from("Danger Passed Null GameKeyEvent"), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).ADD.clone(); java_field }).clone());
        }
    }
    

    // synchronized
    pub fn addForRemoval(&mut self, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) {
        jcall!(self.removalGameKeyEventList).add(crate::java::lang::JavaSelf::java_box_reference(gameKeyEvent.clone()));
    }
    

    // synchronized
    pub fn isForRemoval(&mut self, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) -> bool {
        return jcall!(self.removalGameKeyEventList).contains(crate::java::lang::JavaSelf::java_box_reference(gameKeyEvent.clone()));
    }
    

    // synchronized
    pub fn clear(&mut self) {
        jcall!(self.gameKeyEventList).clear();
    }
    

    // synchronized
    pub fn removeNonAIInputGameKeyEvents(&mut self) {
        let mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = self.gameKeyEventList.clone();
        let mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>> = None;
        {
            let mut index: i32 = jcall!(list).size();
            while { index -= 1; index } >= 0 {
            gameKeyEvent = { let java_value = ({ let java_object = (jcall!(list).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); java_object.as_ref().and_then(|object| { let boxed = object.borrow(); if let Some(parent) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>>() { return parent.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<GameKeyEvent, _>(parent).expect("ClassCastException: incompatible Java class")); } boxed.downcast_ref::<Option<Rc<RefCell<GameKeyEvent>>>>().expect("ClassCastException").clone() }) }).clone(); java_value };
            if jcall!(gameKeyEvent).getSourceId() != 1 {
                jcall!(list).removeAt(index.clone());
            }
            }
        }
    }
    

    // synchronized
    pub fn update(&mut self) {
        let mut removeList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = self.removalGameKeyEventList.clone();
        let mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = self.gameKeyEventList.clone();
        let mut size: i32 = jcall!(removeList).size();
        for index in (0..size) {
            let mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>> = jcall!(removeList).as_BasicArrayList_mut().objectArray[(index) as usize].clone();
            {
                let mut index2: i32 = jcall!(list).size();
                while { index2 -= 1; index2 } >= 0 {
                if match (&jcall!(list).as_BasicArrayList_mut().objectArray[(index2) as usize], &anyType) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                    jcall!(list).removeAt(index2.clone());
                }
                }
            }
        }
        jcall!(removeList).clear();
    }
    

    pub fn getRemovalGameKeyEventList(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> {
        return self.removalGameKeyEventList.clone();
    }
    

    pub fn getGameKeyEventList(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> {
        return self.gameKeyEventList.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " GameInput ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            commonStrings: None,
            gameKeyEventList: None,
            removalGameKeyEventList: None,
            isRemoveDuplicateKeyPresses: false,
        }
    }
}
pub trait GameInputDyn: std::any::Any {
    fn as_GameInput(&self) -> &GameInput;
    fn as_GameInput_mut(&mut self) -> &mut GameInput;
    fn add(&mut self, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) { GameInput::add(self.as_GameInput_mut(), gameKeyEvent) }
    fn addForRemoval(&mut self, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) { GameInput::addForRemoval(self.as_GameInput_mut(), gameKeyEvent) }
    fn isForRemoval(&mut self, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) -> bool { GameInput::isForRemoval(self.as_GameInput_mut(), gameKeyEvent) }
    fn clear(&mut self) { GameInput::clear(self.as_GameInput_mut()) }
    fn removeNonAIInputGameKeyEvents(&mut self) { GameInput::removeNonAIInputGameKeyEvents(self.as_GameInput_mut()) }
    fn update(&mut self) { GameInput::update(self.as_GameInput_mut()) }
    fn getRemovalGameKeyEventList(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> { GameInput::getRemovalGameKeyEventList(self.as_GameInput_mut()) }
    fn getGameKeyEventList(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> { GameInput::getGameKeyEventList(self.as_GameInput_mut()) }
}
impl GameInputDyn for GameInput {
    fn as_GameInput(&self) -> &GameInput { self }
    fn as_GameInput_mut(&mut self) -> &mut GameInput { self }
}


