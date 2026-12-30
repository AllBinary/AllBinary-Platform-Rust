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
// package org.allbinary.input.motion.button
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::input::InputFactory::InputFactory;
use crate::org::allbinary::game::input::mapping::InputToGameKeyMapping::InputToGameKeyMapping;
use crate::org::allbinary::logic::NullUtil::NullUtil;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::string::CommonLabels::CommonLabels;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use super::TouchButtonInput::TouchButtonInput;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BasicTouchInputFactory {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub SPECIAL_BUTTON_SEVEN_TESTING_ONLY: Option<Rc<RefCell<TouchButtonInput>>>,
    pub SPECIAL_BUTTON_EIGHT_TESTING_ONLY: Option<Rc<RefCell<TouchButtonInput>>>,
    pub SPECIAL_BUTTON_SIX: Option<Rc<RefCell<TouchButtonInput>>>,
    pub SPECIAL_BUTTON_FIVE: Option<Rc<RefCell<TouchButtonInput>>>,
    pub SPECIAL_BUTTON_FOUR: Option<Rc<RefCell<TouchButtonInput>>>,
    pub SPECIAL_BUTTON_THREE: Option<Rc<RefCell<TouchButtonInput>>>,
    pub SPECIAL_BUTTON_TWO: Option<Rc<RefCell<TouchButtonInput>>>,
    pub SPECIAL_BUTTON_ONE: Option<Rc<RefCell<TouchButtonInput>>>,
    pub UP: Option<Rc<RefCell<TouchButtonInput>>>,
    pub LEFT: Option<Rc<RefCell<TouchButtonInput>>>,
    pub RIGHT: Option<Rc<RefCell<TouchButtonInput>>>,
    pub DOWN: Option<Rc<RefCell<TouchButtonInput>>>,
    pub NONE: Option<Rc<RefCell<TouchButtonInput>>>,
    pub initialized: bool,
    pub list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BasicTouchInputFactory
impl crate::java::lang::JavaCycles::JavaTrace for BasicTouchInputFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SPECIAL_BUTTON_SEVEN_TESTING_ONLY, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SPECIAL_BUTTON_EIGHT_TESTING_ONLY, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SPECIAL_BUTTON_SIX, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SPECIAL_BUTTON_FIVE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SPECIAL_BUTTON_FOUR, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SPECIAL_BUTTON_THREE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SPECIAL_BUTTON_TWO, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SPECIAL_BUTTON_ONE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.UP, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.LEFT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.RIGHT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.DOWN, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.NONE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.list, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SPECIAL_BUTTON_SEVEN_TESTING_ONLY);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SPECIAL_BUTTON_EIGHT_TESTING_ONLY);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SPECIAL_BUTTON_SIX);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SPECIAL_BUTTON_FIVE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SPECIAL_BUTTON_FOUR);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SPECIAL_BUTTON_THREE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SPECIAL_BUTTON_TWO);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SPECIAL_BUTTON_ONE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.UP);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.LEFT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.RIGHT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.DOWN);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.NONE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.list);
    }
}

pub static mut BasicTouchInputFactory_instance: std::cell::LazyCell<Option<Rc<RefCell<Box<dyn std::any::Any>>>>> = std::cell::LazyCell::new(|| ({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT.clone(); java_field }).clone());

impl BasicTouchInputFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<BasicTouchInputFactory>>> {
        if match (&unsafe { BasicTouchInputFactory_instance.clone() }, &({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            unsafe { *BasicTouchInputFactory_instance = crate::java_into_object(BasicTouchInputFactory::new()) };
        }
        return { let java_object = (unsafe { BasicTouchInputFactory_instance.clone() }).clone(); java_object.as_ref().and_then(|object| object.borrow().downcast_ref::<Option<Rc<RefCell<BasicTouchInputFactory>>>>().expect("ClassCastException").clone()) };
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            SPECIAL_BUTTON_SEVEN_TESTING_ONLY: None,
            SPECIAL_BUTTON_EIGHT_TESTING_ONLY: None,
            SPECIAL_BUTTON_SIX: None,
            SPECIAL_BUTTON_FIVE: None,
            SPECIAL_BUTTON_FOUR: None,
            SPECIAL_BUTTON_THREE: None,
            SPECIAL_BUTTON_TWO: None,
            SPECIAL_BUTTON_ONE: None,
            UP: None,
            LEFT: None,
            RIGHT: None,
            DOWN: None,
            NONE: None,
            initialized: false,
            list: None,
        };
        this.logUtil = LogUtil::getInstance();
        this.initialized = false;
        this.list = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        let mut MAX: i32 = ({ let java_field = jcall!(InputFactory::getInstance()).MAX.clone(); java_field }).clone();
        this.SPECIAL_BUTTON_SEVEN_TESTING_ONLY = TouchButtonInput::new(MAX - 41, String::from("Button 7 - Testing Only May Cross Over Key Values"));
        this.SPECIAL_BUTTON_EIGHT_TESTING_ONLY = TouchButtonInput::new(MAX - 42, String::from("Button 8 - Testing Only May Cross Over Key Values"));
        this.SPECIAL_BUTTON_SIX = TouchButtonInput::new(MAX - 30, String::from("Button 6"));
        this.SPECIAL_BUTTON_FIVE = TouchButtonInput::new(MAX - 31, String::from("Button 5"));
        this.SPECIAL_BUTTON_FOUR = TouchButtonInput::new(MAX - 32, String::from("Button 4"));
        this.SPECIAL_BUTTON_THREE = TouchButtonInput::new(MAX - 33, String::from("Button 3"));
        this.SPECIAL_BUTTON_TWO = TouchButtonInput::new(MAX - 34, String::from("Button 2"));
        this.SPECIAL_BUTTON_ONE = TouchButtonInput::new(MAX - 35, String::from("Button 1"));
        this.UP = TouchButtonInput::new(MAX - 36, String::from("Up Button"));
        this.LEFT = TouchButtonInput::new(MAX - 37, String::from("Left Button"));
        this.RIGHT = TouchButtonInput::new(MAX - 38, String::from("Right Button"));
        this.DOWN = TouchButtonInput::new(MAX - 39, String::from("Down Button"));
        this.NONE = TouchButtonInput::new(MAX - 40, String::from("No Button"));
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    // synchronized
    pub fn init(&mut self, mut inputToGameKeyMapping: Option<Rc<RefCell<InputToGameKeyMapping>>>) {
        if !self.initialized {
            self.initialized = true;
            jcall!(self.list).add(crate::java_into_object(self.UP.clone()));
            jcall!(self.list).add(crate::java_into_object(self.LEFT.clone()));
            jcall!(self.list).add(crate::java_into_object(self.RIGHT.clone()));
            jcall!(self.list).add(crate::java_into_object(self.DOWN.clone()));
            jcall!(self.list).add(crate::java_into_object(self.SPECIAL_BUTTON_TWO.clone()));
            jcall!(self.list).add(crate::java_into_object(self.SPECIAL_BUTTON_FOUR.clone()));
            jcall!(self.list).add(crate::java_into_object(self.SPECIAL_BUTTON_THREE.clone()));
            jcall!(self.list).add(crate::java_into_object(self.SPECIAL_BUTTON_ONE.clone()));
            jcall!(self.list).add(crate::java_into_object(self.SPECIAL_BUTTON_FIVE.clone()));
            jcall!(self.list).add(crate::java_into_object(self.SPECIAL_BUTTON_SIX.clone()));
            jcall!(self.list).add(crate::java_into_object(self.SPECIAL_BUTTON_SIX.clone()));
            jcall!(self.list).add(crate::java_into_object(self.SPECIAL_BUTTON_SEVEN_TESTING_ONLY.clone()));
            jcall!(self.list).add(crate::java_into_object(self.SPECIAL_BUTTON_EIGHT_TESTING_ONLY.clone()));
            { let java_arguments = (self.list.clone(), inputToGameKeyMapping.clone(),); self.updateAllFromList(java_arguments.0, java_arguments.1) };
        }
    }
    

    pub fn updateAll(&mut self, mut inputToGameKeyMapping: Option<Rc<RefCell<InputToGameKeyMapping>>>) {
        { let java_arguments = (self.list.clone(), inputToGameKeyMapping.clone(),); self.updateAllFromList(java_arguments.0, java_arguments.1) };
    }
    

    pub fn updateAllFromList(&mut self, mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>, mut inputToGameKeyMapping: Option<Rc<RefCell<InputToGameKeyMapping>>>) {
        { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(StringMaker::new()).append(({ let java_field = jcall!(CommonLabels::getInstance()).START_LABEL.clone(); java_field }).clone()).appendint(jcall!(list).size()).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("updateAll"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        let mut touchButtonInput: Option<Rc<RefCell<TouchButtonInput>>> = None;
        for index in (0..={ let java_bound = jcall!(list).size() - 1; java_bound }).rev() {
            touchButtonInput = { let java_value = ({ let java_object = (jcall!(list).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); java_object.as_ref().and_then(|object| object.borrow().downcast_ref::<Option<Rc<RefCell<TouchButtonInput>>>>().expect("ClassCastException").clone()) }).clone(); java_value };
            jcall!(touchButtonInput).update(inputToGameKeyMapping.clone());
        }
    }
    

    pub fn getList(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> {
        return self.list.clone();
    }
}

