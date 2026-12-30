// 
// AllBinary Open License Version 1 
// Copyright (c) 2022 AllBinary 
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
// package org.allbinary.game.input.event
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::util::event::EventStrings::EventStrings;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use crate::java::lang::Exception::*;
use super::RawKeyEventListener::RawKeyEventListener;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct RawKeyEventHandler {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub eventListenerInterfaceList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of RawKeyEventHandler
impl crate::java::lang::JavaCycles::JavaTrace for RawKeyEventHandler {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.eventListenerInterfaceList, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.eventListenerInterfaceList);
    }
}

pub static RawKeyEventHandler_instance: crate::JavaStatic<Option<Rc<RefCell<RawKeyEventHandler>>>> = crate::JavaStatic::new(|| RawKeyEventHandler::new());
pub static RawKeyEventHandler_TOTAL_LISTENERS: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("Total Listeners: "));
pub static RawKeyEventHandler_LISTENER_LABEL: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from(" Listener: "));

impl RawKeyEventHandler {
    

    pub fn getInstance() -> Option<Rc<RefCell<RawKeyEventHandler>>> {
        return RawKeyEventHandler_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            eventListenerInterfaceList: None,
        };
        this.logUtil = LogUtil::getInstance();
        this.eventListenerInterfaceList = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn removeAllListeners(&mut self) {
        self.eventListenerInterfaceList = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
    }
    

    pub fn addListeners(&mut self, mut vector: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) {
        let mut eventListenerInterface: Option<Rc<RefCell<dyn RawKeyEventListener>>> = None;
        let mut size: i32 = jcall!(vector).size();
        for index in (0..size) {
            eventListenerInterface = { let java_value = ({ let java_object = (jcall!(vector).get(index.clone())).clone(); java_object.as_ref().and_then(|object| object.borrow().downcast_ref::<Option<Rc<RefCell<dyn RawKeyEventListener>>>>().expect("ClassCastException").clone()) }).clone(); java_value };
            self.addListener(eventListenerInterface.clone());
        }
    }
    

    pub fn addListenerSingleThreaded(&mut self, mut eventListenerInterface: Option<Rc<RefCell<dyn RawKeyEventListener>>>) {
        if !jcall!(self.eventListenerInterfaceList).contains(crate::java_into_object(eventListenerInterface.clone())) {
            jcall!(self.eventListenerInterfaceList).add(crate::java_into_object(eventListenerInterface.clone()));
        }
    }
    

    pub fn addListener(&mut self, mut eventListenerInterface: Option<Rc<RefCell<dyn RawKeyEventListener>>>) {
        if !jcall!(self.eventListenerInterfaceList).contains(crate::java_into_object(eventListenerInterface.clone())) {
            jcall!(self.eventListenerInterfaceList).add(crate::java_into_object(eventListenerInterface.clone()));
        }
    }
    

    pub fn removeListenerSingleThreaded(&mut self, mut eventListenerInterface: Option<Rc<RefCell<dyn RawKeyEventListener>>>) {
        jcall!(self.eventListenerInterfaceList).remove(crate::java_into_object(eventListenerInterface.clone()));
    }
    

    pub fn removeListener(&mut self, mut eventListenerInterface: Option<Rc<RefCell<dyn RawKeyEventListener>>>) {
        jcall!(self.eventListenerInterfaceList).remove(crate::java_into_object(eventListenerInterface.clone()));
    }
    

    // throws Exception
    pub fn fireEvent(&mut self, mut keyCode: i32, mut deviceId: i32, mut repeated: bool) {
        let mut eventListenerInterface: Option<Rc<RefCell<dyn RawKeyEventListener>>> = None;
        let mut index: i32 = 0;
        while index < jcall!(self.eventListenerInterfaceList).size() {
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                eventListenerInterface = { let java_value = ({ let java_object = (jcall!(self.eventListenerInterfaceList).get(index.clone())).clone(); java_object.as_ref().and_then(|object| object.borrow().downcast_ref::<Option<Rc<RefCell<dyn RawKeyEventListener>>>>().expect("ClassCastException").clone()) }).clone(); java_value };
                self.process(keyCode.clone(), deviceId.clone(), repeated.clone(), eventListenerInterface.clone());
            })) {
                Ok(_) => {}
                Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

                let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
                { let java_receiver = self.logUtil.clone(); let java_arguments = (({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(EventStrings::getInstance()).FIRE_EVENT.clone(); java_field }).clone(), crate::java_into_object(e.clone()),); jcall!(java_receiver).put(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3); };
                }
            }
            index += 1;
        }
    }
    

    // throws Exception
    pub fn process(&mut self, mut keyCode: i32, mut deviceId: i32, mut repeated: bool, mut eventListenerInterface: Option<Rc<RefCell<dyn RawKeyEventListener>>>) {
        jcall!(eventListenerInterface).onEventRaw(keyCode.clone(), deviceId.clone(), repeated.clone());
    }
    

    pub fn getEventListenerInterfaceListP(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> {
        return self.eventListenerInterfaceList.clone();
    }
    

    pub fn toString(&mut self) -> String {
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        jcall!(stringBuffer).append(RawKeyEventHandler_TOTAL_LISTENERS.with(Clone::clone).clone());
        jcall!(stringBuffer).appendint(jcall!(self.eventListenerInterfaceList).size());
        let mut eventListenerInterface: Option<Rc<RefCell<dyn RawKeyEventListener>>> = None;
        let mut index: i32 = 0;
        while index < jcall!(self.eventListenerInterfaceList).size() {
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                eventListenerInterface = { let java_value = ({ let java_object = (jcall!(self.eventListenerInterfaceList).get(index.clone())).clone(); java_object.as_ref().and_then(|object| object.borrow().downcast_ref::<Option<Rc<RefCell<dyn RawKeyEventListener>>>>().expect("ClassCastException").clone()) }).clone(); java_value };
                jcall!(stringBuffer).append(RawKeyEventHandler_LISTENER_LABEL.with(Clone::clone).clone());
                jcall!(stringBuffer).append(jcall!(eventListenerInterface).toString());
            })) {
                Ok(_) => {}
                Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

                let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
                jcall!(self.logUtil).put(({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).TOSTRING.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
                }
            }
            index += 1;
        }
        return jcall!(stringBuffer).toString();
    }
}

