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
// package org.allbinary.input.motion.gesture.observer
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::input::motion::gesture::MotionGestureInput::MotionGestureInput;
use crate::org::allbinary::input::motion::gesture::TouchMotionGestureFactory::TouchMotionGestureFactory;
use crate::org::allbinary::logic::communication::log::ForcedLogUtil::ForcedLogUtil;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObject;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use crate::java::lang::Exception::*;
use super::MotionGestureEventListener::MotionGestureEventListener;
use super::CompleteMotionGestureListenerInterface::CompleteMotionGestureListenerInterface;
use super::MotionGestureEvent::MotionGestureEvent;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct GameMotionGestureListener {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub motionGestureCollection: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
    pub touchGestureCollection: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
    pub signed: Option<Rc<RefCell<dyn CompleteMotionGestureListenerInterface>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of GameMotionGestureListener
impl crate::java::lang::JavaCycles::JavaTrace for GameMotionGestureListener {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.motionGestureCollection, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.touchGestureCollection, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.signed, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.motionGestureCollection);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.touchGestureCollection);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.signed);
    }
}

impl MotionGestureEventListener for GameMotionGestureListener {
    fn onPressedMotionGestureEvent(&mut self, mut ev: Option<Rc<RefCell<MotionGestureEvent>>>) { Self::onPressedMotionGestureEvent(self, ev) }
    fn onUpMotionGestureEvent(&mut self, mut ev: Option<Rc<RefCell<MotionGestureEvent>>>) { Self::onUpMotionGestureEvent(self, ev) }
    fn onDownMotionGestureEvent(&mut self, mut ev: Option<Rc<RefCell<MotionGestureEvent>>>) { Self::onDownMotionGestureEvent(self, ev) }
    fn onLeftMotionGestureEvent(&mut self, mut ev: Option<Rc<RefCell<MotionGestureEvent>>>) { Self::onLeftMotionGestureEvent(self, ev) }
    fn onRightMotionGestureEvent(&mut self, mut ev: Option<Rc<RefCell<MotionGestureEvent>>>) { Self::onRightMotionGestureEvent(self, ev) }
    fn onDiagonalDownRightMotionGestureEvent(&mut self, mut ev: Option<Rc<RefCell<MotionGestureEvent>>>) { Self::onDiagonalDownRightMotionGestureEvent(self, ev) }
    fn onDiagonalDownLeftMotionGestureEvent(&mut self, mut ev: Option<Rc<RefCell<MotionGestureEvent>>>) { Self::onDiagonalDownLeftMotionGestureEvent(self, ev) }
    fn onDiagonalUpRightMotionGestureEvent(&mut self, mut ev: Option<Rc<RefCell<MotionGestureEvent>>>) { Self::onDiagonalUpRightMotionGestureEvent(self, ev) }
    fn onDiagonalUpLeftMotionGestureEvent(&mut self, mut ev: Option<Rc<RefCell<MotionGestureEvent>>>) { Self::onDiagonalUpLeftMotionGestureEvent(self, ev) }
    fn released(&mut self, mut ev: Option<Rc<RefCell<MotionGestureEvent>>>) { Self::released(self, ev) }
}
impl crate::org::allbinary::input::motion::gesture::observer::BaseMotionGestureEventListener::BaseMotionGestureEventListener for GameMotionGestureListener {
    fn onMotionGestureEvent(&mut self, mut ev: Option<Rc<RefCell<MotionGestureEvent>>>) { Self::onMotionGestureEvent(self, ev) }
    fn onScrolledMotionGestureEvent(&mut self, mut motionGestureEvent: Option<Rc<RefCell<MotionGestureEvent>>>) { Self::onScrolledMotionGestureEvent(self, motionGestureEvent) }
}
impl crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface for GameMotionGestureListener {
    fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { Self::onEvent(self, eventObject) }
}

impl GameMotionGestureListener {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut signed: Option<Rc<RefCell<dyn CompleteMotionGestureListenerInterface>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(signed);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut signed: Option<Rc<RefCell<dyn CompleteMotionGestureListenerInterface>>>) {
        let this: &mut Self = self;
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.motionGestureCollection = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        this.touchGestureCollection = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        jcall!(this.logUtil).putF(({ let java_field = jcall!(this.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(this.commonStrings).CONSTRUCTOR.clone(); java_field }).clone());
        this.signed = signed.clone();
    }

    pub fn new(mut signed: Option<Rc<RefCell<dyn CompleteMotionGestureListenerInterface>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(signed);
        this
    }
    

    pub fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) {
        ForcedLogUtil::log(({ let java_field = jcall!(self.commonStrings).NOT_IMPLEMENTED.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())));
    }
    

    pub fn onUpMotionGestureEvent(&mut self, mut ev: Option<Rc<RefCell<MotionGestureEvent>>>) {
        self.onMotionGestureEvent(ev.clone());
    }
    

    pub fn onDownMotionGestureEvent(&mut self, mut ev: Option<Rc<RefCell<MotionGestureEvent>>>) {
        self.onMotionGestureEvent(ev.clone());
    }
    

    pub fn onLeftMotionGestureEvent(&mut self, mut ev: Option<Rc<RefCell<MotionGestureEvent>>>) {
        self.onMotionGestureEvent(ev.clone());
    }
    

    pub fn onRightMotionGestureEvent(&mut self, mut ev: Option<Rc<RefCell<MotionGestureEvent>>>) {
        self.onMotionGestureEvent(ev.clone());
    }
    

    pub fn onDiagonalDownRightMotionGestureEvent(&mut self, mut ev: Option<Rc<RefCell<MotionGestureEvent>>>) {
        self.onMotionGestureEvent(ev.clone());
    }
    

    pub fn onDiagonalDownLeftMotionGestureEvent(&mut self, mut ev: Option<Rc<RefCell<MotionGestureEvent>>>) {
        self.onMotionGestureEvent(ev.clone());
    }
    

    pub fn onDiagonalUpRightMotionGestureEvent(&mut self, mut ev: Option<Rc<RefCell<MotionGestureEvent>>>) {
        self.onMotionGestureEvent(ev.clone());
    }
    

    pub fn onDiagonalUpLeftMotionGestureEvent(&mut self, mut ev: Option<Rc<RefCell<MotionGestureEvent>>>) {
        self.onMotionGestureEvent(ev.clone());
    }
    

    pub fn onPressedMotionGestureEvent(&mut self, mut ev: Option<Rc<RefCell<MotionGestureEvent>>>) {
        { let java_receiver = self.touchGestureCollection.clone(); let java_arguments = ({ let java_argument = crate::java::lang::JavaSelf::java_box_reference(jcall!(ev).getMotionGesture()); java_argument },); jcall!(java_receiver).add(java_arguments.0); };
    }
    

    pub fn released(&mut self, mut ev: Option<Rc<RefCell<MotionGestureEvent>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            { let java_receiver = self.touchGestureCollection.clone(); let java_arguments = ({ let java_argument = crate::java::lang::JavaSelf::java_box_reference(jcall!(ev).getMotionGesture()); java_argument },); jcall!(java_receiver).add(java_arguments.0); };
            jcall!(self.signed).onMotionGestureCompleted(self.touchGestureCollection.clone());
            jcall!(self.touchGestureCollection).clear();
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
            jcall!(stringBuffer).append(({ let java_field = jcall!(self.commonStrings).EXCEPTION_LABEL.clone(); java_field }).clone());
            { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = jcall!(StringUtil::getInstance()).toString({ let java_argument = crate::java::lang::JavaSelf::java_box_reference(jcall!(ev).getMotionGesture()); java_argument }); java_argument },); jcall!(java_receiver).append(java_arguments.0); };
            { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(stringBuffer).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("release"), crate::java_into_object(e.clone()),); jcall!(java_receiver).put(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3); };
            }
        }
    }
    

    pub fn onScrolledMotionGestureEvent(&mut self, mut motionGestureEvent: Option<Rc<RefCell<MotionGestureEvent>>>) {
    }
    

    pub fn onMotionGestureEvent(&mut self, mut ev: Option<Rc<RefCell<MotionGestureEvent>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut motionGestureInput: Option<Rc<RefCell<MotionGestureInput>>> = jcall!(ev).getMotionGesture();
            if match (&motionGestureInput, &({ let java_field = jcall!(TouchMotionGestureFactory::getInstance()).PRESSED.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                self.onPressedMotionGestureEvent(ev.clone());
            } else if match (&motionGestureInput, &({ let java_field = jcall!(TouchMotionGestureFactory::getInstance()).RELEASED.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                self.released(ev.clone());
            } else {
                jcall!(self.motionGestureCollection).add(crate::java::lang::JavaSelf::java_box_reference(motionGestureInput.clone()));
                jcall!(self.signed).onMotionGestureCompleted(self.motionGestureCollection.clone());
                jcall!(self.motionGestureCollection).clear();
                jcall!(self.touchGestureCollection).clear();
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
            jcall!(stringBuffer).append(({ let java_field = jcall!(self.commonStrings).EXCEPTION_LABEL.clone(); java_field }).clone());
            { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = jcall!(StringUtil::getInstance()).toString({ let java_argument = crate::java::lang::JavaSelf::java_box_reference(jcall!(ev).getMotionGesture()); java_argument }); java_argument },); jcall!(java_receiver).append(java_arguments.0); };
            { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(stringBuffer).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("onMotionGestureEvent"), crate::java_into_object(e.clone()),); jcall!(java_receiver).put(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3); };
            }
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn MotionGestureEventListener>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn MotionGestureEventListener>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::input::motion::gesture::observer::BaseMotionGestureEventListener::BaseMotionGestureEventListener>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::input::motion::gesture::observer::BaseMotionGestureEventListener::BaseMotionGestureEventListener>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::input::motion::gesture::observer::MotionGestureEventListener::MotionGestureEventListener>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " GameMotionGestureListener ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            commonStrings: None,
            motionGestureCollection: None,
            touchGestureCollection: None,
            signed: None,
        }
    }
}

