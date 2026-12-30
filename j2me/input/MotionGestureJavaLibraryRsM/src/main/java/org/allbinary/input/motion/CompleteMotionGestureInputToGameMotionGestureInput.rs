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
// package org.allbinary.input.motion
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::input::motion::gesture::TouchMotionGestureFactory::TouchMotionGestureFactory;
use crate::org::allbinary::input::motion::gesture::configuration::MotionGestureConfiguration::MotionGestureConfiguration;
use crate::org::allbinary::input::motion::gesture::configuration::MotionGestureConfigurationFactory::MotionGestureConfigurationFactory;
use crate::org::allbinary::input::motion::touch::action::DiagonalDownLeftTouchInputToGameKeyEventAction::DiagonalDownLeftTouchInputToGameKeyEventAction;
use crate::org::allbinary::input::motion::touch::action::DiagonalDownRightTouchInputToGameKeyEventAction::DiagonalDownRightTouchInputToGameKeyEventAction;
use crate::org::allbinary::input::motion::touch::action::DiagonalUpLeftTouchInputToGameKeyEventAction::DiagonalUpLeftTouchInputToGameKeyEventAction;
use crate::org::allbinary::input::motion::touch::action::DiagonalUpRightTouchInputToGameKeyEventAction::DiagonalUpRightTouchInputToGameKeyEventAction;
use crate::org::allbinary::input::motion::touch::action::DownTouchInputToGameKeyEventAction::DownTouchInputToGameKeyEventAction;
use crate::org::allbinary::input::motion::touch::action::LeftTouchInputToGameKeyEventAction::LeftTouchInputToGameKeyEventAction;
use crate::org::allbinary::input::motion::touch::action::ReleaseTouchInputToGameKeyEventAction::ReleaseTouchInputToGameKeyEventAction;
use crate::org::allbinary::input::motion::touch::action::RightTouchInputToGameKeyEventAction::RightTouchInputToGameKeyEventAction;
use crate::org::allbinary::input::motion::touch::action::UpTouchInputToGameKeyEventAction::UpTouchInputToGameKeyEventAction;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::communication::log::PreLogUtil::PreLogUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct CompleteMotionGestureInputToGameMotionGestureInput {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of CompleteMotionGestureInputToGameMotionGestureInput
impl crate::java::lang::JavaCycles::JavaTrace for CompleteMotionGestureInputToGameMotionGestureInput {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
    }
}

pub static CompleteMotionGestureInputToGameMotionGestureInput_instance: crate::JavaStatic<Option<Rc<RefCell<CompleteMotionGestureInputToGameMotionGestureInput>>>> = crate::JavaStatic::new(|| CompleteMotionGestureInputToGameMotionGestureInput::new());

impl CompleteMotionGestureInputToGameMotionGestureInput {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
        };
        this.logUtil = LogUtil::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<CompleteMotionGestureInputToGameMotionGestureInput>>> {
        return CompleteMotionGestureInputToGameMotionGestureInput_instance.with(Clone::clone).clone();
    }
    

    pub fn init(&mut self) {
        let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            PreLogUtil::put(String::from("Compound Motion Gestures"), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).INIT.clone(); java_field }).clone());
            let mut motionGestureConfiguration: Option<Rc<RefCell<MotionGestureConfiguration>>> = MotionGestureConfigurationFactory::getInstance();
            let mut touchMotionGestureFactory: Option<Rc<RefCell<TouchMotionGestureFactory>>> = TouchMotionGestureFactory::getInstance();
            let mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
            jcall!(list).add(crate::java_into_object(({ let java_field = jcall!(touchMotionGestureFactory).DIAGONAL_DOWN_LEFT.clone(); java_field }).clone()));
            jcall!(motionGestureConfiguration).addMotionGestureAction(list.clone(), DiagonalDownLeftTouchInputToGameKeyEventAction::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::CompleteMotionGestureInputEvent::CompleteMotionGestureInputEventDyn>>));
            list = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
            jcall!(list).add(crate::java_into_object(({ let java_field = jcall!(touchMotionGestureFactory).DIAGONAL_DOWN_RIGHT.clone(); java_field }).clone()));
            jcall!(motionGestureConfiguration).addMotionGestureAction(list.clone(), DiagonalDownRightTouchInputToGameKeyEventAction::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::CompleteMotionGestureInputEvent::CompleteMotionGestureInputEventDyn>>));
            list = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
            jcall!(list).add(crate::java_into_object(({ let java_field = jcall!(touchMotionGestureFactory).DIAGONAL_UP_LEFT.clone(); java_field }).clone()));
            jcall!(motionGestureConfiguration).addMotionGestureAction(list.clone(), DiagonalUpLeftTouchInputToGameKeyEventAction::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::CompleteMotionGestureInputEvent::CompleteMotionGestureInputEventDyn>>));
            list = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
            jcall!(list).add(crate::java_into_object(({ let java_field = jcall!(touchMotionGestureFactory).DIAGONAL_UP_RIGHT.clone(); java_field }).clone()));
            jcall!(motionGestureConfiguration).addMotionGestureAction(list.clone(), DiagonalUpRightTouchInputToGameKeyEventAction::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::CompleteMotionGestureInputEvent::CompleteMotionGestureInputEventDyn>>));
            list = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
            jcall!(list).add(crate::java_into_object(({ let java_field = jcall!(touchMotionGestureFactory).LEFT.clone(); java_field }).clone()));
            jcall!(motionGestureConfiguration).addMotionGestureAction(list.clone(), LeftTouchInputToGameKeyEventAction::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::CompleteMotionGestureInputEvent::CompleteMotionGestureInputEventDyn>>));
            list = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
            jcall!(list).add(crate::java_into_object(({ let java_field = jcall!(touchMotionGestureFactory).RIGHT.clone(); java_field }).clone()));
            jcall!(motionGestureConfiguration).addMotionGestureAction(list.clone(), RightTouchInputToGameKeyEventAction::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::CompleteMotionGestureInputEvent::CompleteMotionGestureInputEventDyn>>));
            list = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
            jcall!(list).add(crate::java_into_object(({ let java_field = jcall!(touchMotionGestureFactory).DOWN.clone(); java_field }).clone()));
            jcall!(motionGestureConfiguration).addMotionGestureAction(list.clone(), DownTouchInputToGameKeyEventAction::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::CompleteMotionGestureInputEvent::CompleteMotionGestureInputEventDyn>>));
            list = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
            jcall!(list).add(crate::java_into_object(({ let java_field = jcall!(touchMotionGestureFactory).UP.clone(); java_field }).clone()));
            jcall!(motionGestureConfiguration).addMotionGestureAction(list.clone(), UpTouchInputToGameKeyEventAction::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::CompleteMotionGestureInputEvent::CompleteMotionGestureInputEventDyn>>));
            list = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
            jcall!(list).add(crate::java_into_object(({ let java_field = jcall!(touchMotionGestureFactory).RELEASED.clone(); java_field }).clone()));
            jcall!(motionGestureConfiguration).addMotionGestureAction(list.clone(), ReleaseTouchInputToGameKeyEventAction::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::CompleteMotionGestureInputEvent::CompleteMotionGestureInputEventDyn>>));
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).INIT.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }
}

