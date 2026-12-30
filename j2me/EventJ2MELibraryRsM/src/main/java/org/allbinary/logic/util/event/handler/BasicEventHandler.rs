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
// package org.allbinary.logic.util.event.handler
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::jsinterop::annotations::JsType;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObject;
use crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface;
use crate::org::allbinary::logic::util::event::EventStrings::EventStrings;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use crate::jsinterop::annotations::JsMethod;
use crate::jsinterop::annotations::JsConstructor;
use crate::jsinterop::annotations::JsProperty;
use crate::java::lang::Exception::*;
use super::BasicEventHandlerInterface::BasicEventHandlerInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BasicEventHandler {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub eventStrings: Option<Rc<RefCell<EventStrings>>>,
    pub eventListenerInterfaceList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BasicEventHandler
impl crate::java::lang::JavaCycles::JavaTrace for BasicEventHandler {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.eventStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.eventListenerInterfaceList, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.eventStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.eventListenerInterfaceList);
    }
}

impl BasicEventHandlerInterface for BasicEventHandler {
    fn addListenerInterface(&mut self, mut eventListenerInterface: Option<Rc<RefCell<dyn EventListenerInterface>>>) { Self::addListenerInterface(self, eventListenerInterface) }
    fn addListeners(&mut self, mut vector: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) { Self::addListeners(self, vector) }
    fn fireEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { Self::fireEvent(self, eventObject) }
    fn removeAllListeners(&mut self) { Self::removeAllListeners(self) }
    fn removeListener(&mut self, mut eventListenerInterface: Option<Rc<RefCell<dyn EventListenerInterface>>>) { Self::removeListener(self, eventListenerInterface) }
}

impl BasicEventHandler {
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            commonStrings: None,
            eventStrings: None,
            eventListenerInterfaceList: None,
        };
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.eventStrings = EventStrings::getInstance();
        this.eventListenerInterfaceList = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn removeAllListeners(&mut self) {
        self.eventListenerInterfaceList = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
    }
    

    pub fn addListeners(&mut self, mut vector: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) {
        let mut eventListenerInterface: Option<Rc<RefCell<dyn EventListenerInterface>>> = None;
        let mut size: i32 = jcall!(vector).size();
        for index in (0..size) {
            eventListenerInterface = { let java_value = ({ let java_object = (jcall!(vector).get(index.clone())).clone(); java_object.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } object.borrow().downcast_ref::<Option<Rc<RefCell<dyn EventListenerInterface>>>>().expect("ClassCastException").clone() }) }).clone(); java_value };
            { let java_arguments = (eventListenerInterface.clone(),); <dyn crate::org::allbinary::logic::util::event::handler::BasicEventHandler::BasicEventHandlerDyn>::addListenerInterface(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::logic::util::event::handler::BasicEventHandler::BasicEventHandlerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        }
    }
    

    pub fn removeListeners(&mut self, mut vector: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) {
        let mut eventListenerInterface: Option<Rc<RefCell<dyn EventListenerInterface>>> = None;
        let mut size: i32 = jcall!(vector).size();
        for index in (0..size) {
            eventListenerInterface = { let java_value = ({ let java_object = (jcall!(vector).get(index.clone())).clone(); java_object.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } object.borrow().downcast_ref::<Option<Rc<RefCell<dyn EventListenerInterface>>>>().expect("ClassCastException").clone() }) }).clone(); java_value };
            { let java_arguments = (eventListenerInterface.clone(),); <dyn crate::org::allbinary::logic::util::event::handler::BasicEventHandler::BasicEventHandlerDyn>::removeListener(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::logic::util::event::handler::BasicEventHandler::BasicEventHandlerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        }
    }
    

    pub fn addListenerSingleThreaded(&mut self, mut eventListenerInterface: Option<Rc<RefCell<dyn EventListenerInterface>>>) {
        if !jcall!(self.eventListenerInterfaceList).contains(crate::java::lang::JavaSelf::java_box_reference(eventListenerInterface.clone())) {
            jcall!(self.eventListenerInterfaceList).add(crate::java::lang::JavaSelf::java_box_reference(eventListenerInterface.clone()));
        }
    }
    

    pub fn addListenerInterface(&mut self, mut eventListenerInterface: Option<Rc<RefCell<dyn EventListenerInterface>>>) {
        if !jcall!(self.eventListenerInterfaceList).contains(crate::java::lang::JavaSelf::java_box_reference(eventListenerInterface.clone())) {
            jcall!(self.eventListenerInterfaceList).add(crate::java::lang::JavaSelf::java_box_reference(eventListenerInterface.clone()));
        }
    }
    

    pub fn removeListenerSingleThreaded(&mut self, mut eventListenerInterface: Option<Rc<RefCell<dyn EventListenerInterface>>>) {
        jcall!(self.eventListenerInterfaceList).remove(crate::java::lang::JavaSelf::java_box_reference(eventListenerInterface.clone()));
    }
    

    pub fn removeListener(&mut self, mut eventListenerInterface: Option<Rc<RefCell<dyn EventListenerInterface>>>) {
        jcall!(self.eventListenerInterfaceList).remove(crate::java::lang::JavaSelf::java_box_reference(eventListenerInterface.clone()));
    }
    

    // throws Exception
    pub fn fireEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) {
        let mut eventListenerInterface: Option<Rc<RefCell<dyn EventListenerInterface>>> = None;
        let mut index: i32 = 0;
        while index < jcall!(self.eventListenerInterfaceList).size() {
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                eventListenerInterface = { let java_value = ({ let java_object = (jcall!(self.eventListenerInterfaceList).get(index.clone())).clone(); java_object.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } object.borrow().downcast_ref::<Option<Rc<RefCell<dyn EventListenerInterface>>>>().expect("ClassCastException").clone() }) }).clone(); java_value };
                BasicEventHandlerDyn::process(crate::java::lang::JavaSelf::java_self_dyn::<dyn BasicEventHandlerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), eventObject.clone(), eventListenerInterface.clone());
            })) {
                Ok(_) => {}
                Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

                jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.eventStrings).FIRE_EVENT.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
                }
            }
            index += 1;
        }
    }
    

    // throws Exception
    pub fn process(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>, mut eventListenerInterface: Option<Rc<RefCell<dyn EventListenerInterface>>>) {
        jcall!(eventListenerInterface).onEvent(eventObject.clone());
    }
    

    pub fn getEventListenerInterfaceListP(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> {
        return self.eventListenerInterfaceList.clone();
    }
    

    pub fn toString(&mut self) -> String {
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        jcall!(stringBuffer).append(({ let java_field = jcall!(self.eventStrings).TOTAL_LISTENERS.clone(); java_field }).clone());
        { let java_receiver = stringBuffer.clone(); let java_arguments = (jcall!(self.eventListenerInterfaceList).size(),); jcall!(java_receiver).appendint(java_arguments.0); };
        let mut eventListenerInterface: Option<Rc<RefCell<dyn EventListenerInterface>>> = None;
        let mut index: i32 = 0;
        while index < jcall!(self.eventListenerInterfaceList).size() {
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                eventListenerInterface = { let java_value = ({ let java_object = (jcall!(self.eventListenerInterfaceList).get(index.clone())).clone(); java_object.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } object.borrow().downcast_ref::<Option<Rc<RefCell<dyn EventListenerInterface>>>>().expect("ClassCastException").clone() }) }).clone(); java_value };
                jcall!(stringBuffer).append(({ let java_field = jcall!(self.eventStrings).LISTENER_LABEL.clone(); java_field }).clone());
                { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = jcall!(eventListenerInterface).toString(); java_argument },); jcall!(java_receiver).append(java_arguments.0); };
            })) {
                Ok(_) => {}
                Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

                jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).TOSTRING.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
                }
            }
            index += 1;
        }
        return jcall!(stringBuffer).toString();
    }
    

    // throws Exception
    pub fn fireEventOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn BasicEventHandlerDyn>>>, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) {
        let mut eventListenerInterface: Option<Rc<RefCell<dyn EventListenerInterface>>> = None;
        let mut index: i32 = 0;
        while index < jcall!(({ let java_field = jcall!(sharedReceiver).as_BasicEventHandler_mut().eventListenerInterfaceList.clone(); java_field })).size() {
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                eventListenerInterface = { let java_value = ({ let java_object = (jcall!(({ let java_field = jcall!(sharedReceiver).as_BasicEventHandler_mut().eventListenerInterfaceList.clone(); java_field })).get(index.clone())).clone(); java_object.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } object.borrow().downcast_ref::<Option<Rc<RefCell<dyn EventListenerInterface>>>>().expect("ClassCastException").clone() }) }).clone(); java_value };
                { use crate::org::allbinary::game::combat::destroy::event::DestroyedEventHandler::DestroyedEventHandler; if let Some(handler) = crate::java::lang::JavaSelf::java_interface_cast::<DestroyedEventHandler,_>(&sharedReceiver) { DestroyedEventHandler::processOnReference(Some(handler), eventObject.clone(), eventListenerInterface.clone()); } else { jcall!(sharedReceiver).process(eventObject.clone(), eventListenerInterface.clone()); } };
            })) {
                Ok(_) => {}
                Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

                jcall!(({ let java_field = jcall!(sharedReceiver).as_BasicEventHandler_mut().logUtil.clone(); java_field })).put(({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_BasicEventHandler_mut().commonStrings.clone(); java_field })).EXCEPTION.clone(); java_field }).clone(), crate::java::lang::JavaSelf::java_box_reference(sharedReceiver.clone()), ({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_BasicEventHandler_mut().eventStrings.clone(); java_field })).FIRE_EVENT.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
                }
            }
            index += 1;
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn BasicEventHandlerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn BasicEventHandlerInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " BasicEventHandler ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::event::handler::BasicEventHandler::BasicEventHandlerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::handler::BasicEventHandler::BasicEventHandlerDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            commonStrings: None,
            eventStrings: None,
            eventListenerInterfaceList: None,
        }
    }
}
pub trait BasicEventHandlerDyn: std::any::Any + crate::org::allbinary::logic::util::event::handler::BasicEventHandlerInterface::BasicEventHandlerInterface {
    fn as_BasicEventHandler(&self) -> &BasicEventHandler;
    fn as_BasicEventHandler_mut(&mut self) -> &mut BasicEventHandler;
    fn removeListeners(&mut self, mut vector: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) { BasicEventHandler::removeListeners(self.as_BasicEventHandler_mut(), vector) }
    fn addListenerSingleThreaded(&mut self, mut eventListenerInterface: Option<Rc<RefCell<dyn EventListenerInterface>>>) { BasicEventHandler::addListenerSingleThreaded(self.as_BasicEventHandler_mut(), eventListenerInterface) }
    fn removeListenerSingleThreaded(&mut self, mut eventListenerInterface: Option<Rc<RefCell<dyn EventListenerInterface>>>) { BasicEventHandler::removeListenerSingleThreaded(self.as_BasicEventHandler_mut(), eventListenerInterface) }
    fn process(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>, mut eventListenerInterface: Option<Rc<RefCell<dyn EventListenerInterface>>>) { BasicEventHandler::process(self.as_BasicEventHandler_mut(), eventObject, eventListenerInterface) }
    fn getEventListenerInterfaceListP(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> { BasicEventHandler::getEventListenerInterfaceListP(self.as_BasicEventHandler_mut()) }
}
impl BasicEventHandlerDyn for BasicEventHandler {
    fn as_BasicEventHandler(&self) -> &BasicEventHandler { self }
    fn as_BasicEventHandler_mut(&mut self) -> &mut BasicEventHandler { self }
}


