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
// package org.allbinary.input
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::android::input::motion::AnalogLocationInputProcessor::AnalogLocationInputProcessor;
use crate::org::allbinary::game::input::GameInputProcessor::GameInputProcessor;
use crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface;
use crate::org::allbinary::game::input::GameKeyFactory::GameKeyFactory;
use crate::org::allbinary::game::input::analog::AnalogLocationInput::AnalogLocationInput;
use crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent;
use crate::org::allbinary::game::input::event::GameKeyEventFactory::GameKeyEventFactory;
use crate::org::allbinary::graphics::CustomGPoint::CustomGPoint;
use crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManager;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct DirectionalAnalogLocationInputProcessor {
    pub base: AnalogLocationInputProcessor,
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub inputProcessorArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::input::GameInputProcessor::GameInputProcessorDyn>>>>,
    pub gameKeyFactory: Option<Rc<RefCell<GameKeyFactory>>>,
    pub leftGameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>,
    pub rightGameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>,
    pub upGameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>,
    pub downGameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>,
    pub leftTriggerGameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>,
    pub rightTriggerGameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of DirectionalAnalogLocationInputProcessor
impl crate::java::lang::JavaCycles::JavaTrace for DirectionalAnalogLocationInputProcessor {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.inputProcessorArray, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameKeyFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.leftGameKeyEvent, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.rightGameKeyEvent, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.upGameKeyEvent, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.downGameKeyEvent, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.leftTriggerGameKeyEvent, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.rightTriggerGameKeyEvent, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.inputProcessorArray);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameKeyFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.leftGameKeyEvent);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.rightGameKeyEvent);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.upGameKeyEvent);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.downGameKeyEvent);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.leftTriggerGameKeyEvent);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.rightTriggerGameKeyEvent);
    }
}

impl GameKeyEventSourceInterface for DirectionalAnalogLocationInputProcessor {
    fn getSourceId(&mut self) -> i32 { Self::getSourceId(self) }
}

impl DirectionalAnalogLocationInputProcessor {
    

    pub fn new_struct(mut inputProcessorArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::input::GameInputProcessor::GameInputProcessorDyn>>>>) -> Self {
        let mut this = Self {
            base: AnalogLocationInputProcessor::new_struct(),
            logUtil: None,
            inputProcessorArray: Vec::new(),
            gameKeyFactory: None,
            leftGameKeyEvent: None,
            rightGameKeyEvent: None,
            upGameKeyEvent: None,
            downGameKeyEvent: None,
            leftTriggerGameKeyEvent: None,
            rightTriggerGameKeyEvent: None,
        };
        this.logUtil = LogUtil::getInstance();
        this.gameKeyFactory = GameKeyFactory::getInstance();
        this.leftGameKeyEvent = crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent_NONE.with(Clone::clone).clone();
        this.rightGameKeyEvent = crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent_NONE.with(Clone::clone).clone();
        this.upGameKeyEvent = crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent_NONE.with(Clone::clone).clone();
        this.downGameKeyEvent = crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent_NONE.with(Clone::clone).clone();
        this.leftTriggerGameKeyEvent = crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent_NONE.with(Clone::clone).clone();
        this.rightTriggerGameKeyEvent = crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent_NONE.with(Clone::clone).clone();
        this.inputProcessorArray = inputProcessorArray.clone();
        this
    }

    pub fn new(mut inputProcessorArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::input::GameInputProcessor::GameInputProcessorDyn>>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(inputProcessorArray.clone()))));
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            jcall!(this).leftGameKeyEvent = { let java_value = (jcall!(GameKeyEventFactory::getInstance()).getInstanceForInput(this.clone().map(|reference| reference as Rc<RefCell<dyn GameKeyEventSourceInterface>>), ({ let java_field = jcall!(jcall!(this).gameKeyFactory).LEFT.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>))).clone(); java_value };
            jcall!(this).rightGameKeyEvent = { let java_value = (jcall!(GameKeyEventFactory::getInstance()).getInstanceForInput(this.clone().map(|reference| reference as Rc<RefCell<dyn GameKeyEventSourceInterface>>), ({ let java_field = jcall!(jcall!(this).gameKeyFactory).RIGHT.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>))).clone(); java_value };
            jcall!(this).upGameKeyEvent = { let java_value = (jcall!(GameKeyEventFactory::getInstance()).getInstanceForInput(this.clone().map(|reference| reference as Rc<RefCell<dyn GameKeyEventSourceInterface>>), ({ let java_field = jcall!(jcall!(this).gameKeyFactory).UP.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>))).clone(); java_value };
            jcall!(this).downGameKeyEvent = { let java_value = (jcall!(GameKeyEventFactory::getInstance()).getInstanceForInput(this.clone().map(|reference| reference as Rc<RefCell<dyn GameKeyEventSourceInterface>>), ({ let java_field = jcall!(jcall!(this).gameKeyFactory).DOWN.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>))).clone(); java_value };
            jcall!(this).leftTriggerGameKeyEvent = { let java_value = (jcall!(GameKeyEventFactory::getInstance()).getInstanceForInput(this.clone().map(|reference| reference as Rc<RefCell<dyn GameKeyEventSourceInterface>>), ({ let java_field = jcall!(jcall!(this).gameKeyFactory).KEY_NUM0.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>))).clone(); java_value };
            jcall!(this).rightTriggerGameKeyEvent = { let java_value = (jcall!(GameKeyEventFactory::getInstance()).getInstanceForInput(this.clone().map(|reference| reference as Rc<RefCell<dyn GameKeyEventSourceInterface>>), ({ let java_field = jcall!(jcall!(this).gameKeyFactory).KEY_NUM5.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>))).clone(); java_value };
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
            jcall!(jcall!(this).logUtil).put(({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).CONSTRUCTOR.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
        this
    }
    

    pub fn process(&mut self, mut allbinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut analogLocationInput: Option<Rc<RefCell<AnalogLocationInput>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut customGPoint: Option<Rc<RefCell<CustomGPoint>>> = None;
            customGPoint = { let java_value = (jcall!(analogLocationInput).getCustomGPoint()).clone(); java_value };
            let mut x: i32 = jcall!(customGPoint).getX();
            let mut y: i32 = jcall!(customGPoint).getY();
            let mut leftTrigger: i32 = jcall!(analogLocationInput).getLeftTrigger();
            let mut rightTrigger: i32 = jcall!(analogLocationInput).getRightTrigger();
            if x < 0 {
                jcall!(self.inputProcessorArray[(jcall!(self.leftGameKeyEvent).getKey()) as usize]).processAnalog(allbinaryLayerManager.clone(), self.leftGameKeyEvent.clone(), x.clone());
            } else if x > 0 {
                jcall!(self.inputProcessorArray[(jcall!(self.rightGameKeyEvent).getKey()) as usize]).processAnalog(allbinaryLayerManager.clone(), self.rightGameKeyEvent.clone(), x.clone());
            }
            if y < 0 {
                jcall!(self.inputProcessorArray[(jcall!(self.downGameKeyEvent).getKey()) as usize]).processAnalog(allbinaryLayerManager.clone(), self.downGameKeyEvent.clone(), y.clone());
            } else if y > 0 {
                jcall!(self.inputProcessorArray[(jcall!(self.upGameKeyEvent).getKey()) as usize]).processAnalog(allbinaryLayerManager.clone(), self.upGameKeyEvent.clone(), y.clone());
            }
            if leftTrigger > 0 {
                jcall!(self.inputProcessorArray[(jcall!(self.leftTriggerGameKeyEvent).getKey()) as usize]).processAnalog(allbinaryLayerManager.clone(), self.leftTriggerGameKeyEvent.clone(), leftTrigger.clone());
            }
            if rightTrigger > 0 {
                jcall!(self.inputProcessorArray[(jcall!(self.rightTriggerGameKeyEvent).getKey()) as usize]).processAnalog(allbinaryLayerManager.clone(), self.rightTriggerGameKeyEvent.clone(), rightTrigger.clone());
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
            jcall!(self.logUtil).put(String::from("Unable to process analog input"), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).PROCESS.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn getSourceId(&mut self) -> i32 {
        return 0;
    }
}
impl std::ops::Deref for DirectionalAnalogLocationInputProcessor {
    type Target = AnalogLocationInputProcessor;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for DirectionalAnalogLocationInputProcessor {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::android::input::motion::AnalogLocationInputProcessor::AnalogLocationInputProcessorDyn for DirectionalAnalogLocationInputProcessor {
    fn as_AnalogLocationInputProcessor(&self) -> &crate::org::allbinary::android::input::motion::AnalogLocationInputProcessor::AnalogLocationInputProcessor { &self.base }
    fn as_AnalogLocationInputProcessor_mut(&mut self) -> &mut crate::org::allbinary::android::input::motion::AnalogLocationInputProcessor::AnalogLocationInputProcessor { &mut self.base }
    fn process(&mut self, mut allbinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut analogLocationInput: Option<Rc<RefCell<AnalogLocationInput>>>) { Self::process(self, allbinaryLayerManager, analogLocationInput) }
}


