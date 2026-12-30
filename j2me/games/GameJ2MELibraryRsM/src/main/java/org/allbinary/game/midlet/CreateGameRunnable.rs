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
// package org.allbinary.game.midlet
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use crate::Runnable;
use super::*;
use crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvas;
use crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvasFactory::ProgressCanvasFactory;
use crate::org::allbinary::graphics::displayable::command::MyCommandsFactory::MyCommandsFactory;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::util::ABHashtable::ABHashtable;
use crate::java::lang::Exception::*;
use super::DemoGameMidlet::DemoGameMidlet;
use super::DemoGameMidletEvent::DemoGameMidletEvent;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct CreateGameRunnable {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub demoGameMidlet: Option<Rc<RefCell<dyn crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidletDyn>>>,
    pub hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>,
    pub startGameMidletEvent: Option<Rc<RefCell<DemoGameMidletEvent>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of CreateGameRunnable
impl crate::java::lang::JavaCycles::JavaTrace for CreateGameRunnable {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.demoGameMidlet, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.hashtable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.startGameMidletEvent, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.demoGameMidlet);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.hashtable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.startGameMidletEvent);
    }
}

impl Runnable for CreateGameRunnable {
    fn run(&mut self) { Self::run(self) }
}

impl CreateGameRunnable {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut demoGameMidlet: Option<Rc<RefCell<dyn crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidletDyn>>>, mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(demoGameMidlet, hashtable);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut demoGameMidlet: Option<Rc<RefCell<dyn crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidletDyn>>>, mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>) {
        let this: &mut Self = self;
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.demoGameMidlet = demoGameMidlet.clone();
        this.hashtable = hashtable.clone();
        this.startGameMidletEvent = { let java_value = (DemoGameMidletEvent::new(crate::java_into_object(crate::java::lang::JavaSelf::java_self::<crate::org::allbinary::game::midlet::CreateGameRunnable::CreateGameRunnable>(crate::java::lang::JavaSelf::java_self_address(&*this))), { let java_argument = ({ let java_field = jcall!(DemoGameMidletStateFactory::DemoGameMidletStateFactory::getInstance()).START_GAME.clone(); java_field }).clone(); java_argument })).clone(); java_value };
    }

    pub fn new(mut demoGameMidlet: Option<Rc<RefCell<dyn crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidletDyn>>>, mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(demoGameMidlet, hashtable);
        this
    }
    

    pub fn run(&mut self) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START_RUNNABLE.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).RUN.clone(); java_field }).clone());
            let mut progressCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>>> = ProgressCanvasFactory::getInstance();
            { let java_receiver = self.demoGameMidlet.clone(); let java_arguments = (({ let java_field = jcall!(MyCommandsFactory::getInstance()).SET_DISPLAYABLE.clone(); java_field }).clone(), progressCanvas.clone().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>),); jcall!(java_receiver).as_DemoGameMidlet_mut().commandAction(java_arguments.0, java_arguments.1); };
            jcall!(self.demoGameMidlet).stopGameCanvasRunnableInterface();
            { let java_receiver = self.demoGameMidlet.clone(); let java_arguments = ({ let receiver = (self.demoGameMidlet).clone(); let reference = receiver.as_ref().expect("null canvas factory"); let function = reference.borrow().createGameCanvasRunnableInterfaceOnReferenceFn(); function(reference.as_ref().as_ptr() as *mut () as usize) },); jcall!(java_receiver).setGameCanvasRunnableInterface(java_arguments.0); };
            jcall!(jcall!(self.demoGameMidlet).getGameCanvasRunnableInterface()).setLoadStateHashtable(self.hashtable.clone());
            jcall!(self.demoGameMidlet).startGameCanvasRunnableInterface();
            jcall!(DemoGameMidletEventHandler::DemoGameMidletEventHandler::getInstance()).fireEvent(self.startGameMidletEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>));
            jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).END_RUNNABLE.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).RUN.clone(); java_field }).clone());
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).RUN.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " CreateGameRunnable ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            commonStrings: None,
            demoGameMidlet: None,
            hashtable: None,
            startGameMidletEvent: None,
        }
    }
}

