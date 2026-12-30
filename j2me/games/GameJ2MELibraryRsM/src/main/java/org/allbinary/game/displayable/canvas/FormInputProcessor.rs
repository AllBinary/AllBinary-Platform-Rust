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
// package org.allbinary.game.displayable.canvas
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Canvas::Canvas;
use crate::org::allbinary::game::input::GameKey::GameKey;
use crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface;
use crate::org::allbinary::game::input::GameKeyFactory::GameKeyFactory;
use crate::org::allbinary::game::input::Input::Input;
use crate::org::allbinary::game::input::InputFactory::InputFactory;
use crate::org::allbinary::game::input::InputProcessor::InputProcessor;
use crate::org::allbinary::game::input::PlatformKeyFactory::PlatformKeyFactory;
use crate::org::allbinary::game::input::event::DownKeyEventHandler::DownKeyEventHandler;
use crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent;
use crate::org::allbinary::game::input::event::GameKeyEventFactory::GameKeyEventFactory;
use crate::org::allbinary::game::input::event::UpGameKeyEventHandler::UpGameKeyEventHandler;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::communication::log::PreLogUtil::PreLogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::string::CommonSeps::CommonSeps;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Exception::*;
use super::AllBinaryGameCanvas::AllBinaryGameCanvas;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct FormInputProcessor {
    pub base: InputProcessor,
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub gameKeyEventFactory: Option<Rc<RefCell<GameKeyEventFactory>>>,
    pub downKeyEventHandler: Option<Rc<RefCell<DownKeyEventHandler>>>,
    pub upGameKeyEventHandler: Option<Rc<RefCell<UpGameKeyEventHandler>>>,
    pub inputFactory: Option<Rc<RefCell<InputFactory>>>,
    pub platformKeyFactory: Option<Rc<RefCell<PlatformKeyFactory>>>,
    pub allBinaryGameCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of FormInputProcessor
impl crate::java::lang::JavaCycles::JavaTrace for FormInputProcessor {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameKeyEventFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.downKeyEventHandler, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.upGameKeyEventHandler, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.inputFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.platformKeyFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.allBinaryGameCanvas, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameKeyEventFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.downKeyEventHandler);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.upGameKeyEventHandler);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.inputFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.platformKeyFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.allBinaryGameCanvas);
    }
}


impl FormInputProcessor {
    

    pub fn new_struct(mut allBinaryGameCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>>) -> Self {
        let mut this = Self {
            base: InputProcessor::new_struct(),
            logUtil: None,
            commonStrings: None,
            gameKeyEventFactory: None,
            downKeyEventHandler: None,
            upGameKeyEventHandler: None,
            inputFactory: None,
            platformKeyFactory: None,
            allBinaryGameCanvas: None,
        };
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.gameKeyEventFactory = GameKeyEventFactory::getInstance();
        this.downKeyEventHandler = DownKeyEventHandler::getInstance();
        this.upGameKeyEventHandler = UpGameKeyEventHandler::getInstance();
        this.inputFactory = InputFactory::getInstance();
        this.platformKeyFactory = PlatformKeyFactory::getInstance();
        this.allBinaryGameCanvas = allBinaryGameCanvas.clone();
        this
    }

    pub fn new(mut allBinaryGameCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(allBinaryGameCanvas)))))
    }
    

    pub fn keyPressedByDevice(&mut self, mut keyCode: i32, mut deviceId: i32) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            PreLogUtil::put({ let java_argument = jcall!(StringMaker::new()).append(({ let java_field = jcall!(self.inputFactory).KEY_CODE_LABEL.clone(); java_field }).clone()).appendint(keyCode.clone()).append(({ let java_field = jcall!(CommonSeps::getInstance()).SPACE.clone(); java_field }).clone()).append(({ let java_field = jcall!(self.inputFactory).DEVICE_ID_LABEL.clone(); java_field }).clone()).appendint(deviceId.clone()).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.gameInputStrings).KEY_PRESSED.clone(); java_field }).clone());
            let mut input: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>> = jcall!(self.inputFactory).getInstanceById(keyCode.clone());
            let mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>> = jcall!(self.gameKeyEventFactory).getInstanceForInput(self.allBinaryGameCanvas.clone().map(|_java_reference| -> Rc<RefCell<dyn GameKeyEventSourceInterface>> { let source = Some(_java_reference); crate::java::lang::JavaSelf::java_interface_register(&source); crate::java::lang::JavaSelf::java_interface_cast(&source).expect("ClassCastException: incompatible Java interface") }), input.clone());
            jcall!(self.downKeyEventHandler).fireEventForGameKeyEvent(gameKeyEvent.clone());
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.gameInputStrings).ADD_KEY_EVENT.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn keyReleasedByDevice(&mut self, mut canvas: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>>, mut keyCode: i32, mut deviceId: i32) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut input: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>> = jcall!(self.inputFactory).getInstanceById(keyCode.clone());
            if jcall!(self.platformKeyFactory).isEnter(input.clone()) {
                PreLogUtil::put({ let java_argument = jcall!(StringMaker::new()).append(({ let java_field = jcall!(self.inputFactory).KEY_CODE_LABEL.clone(); java_field }).clone()).appendint(keyCode.clone()).append(({ let java_field = jcall!(CommonSeps::getInstance()).SPACE.clone(); java_field }).clone()).append(({ let java_field = jcall!(self.inputFactory).DEVICE_ID_LABEL.clone(); java_field }).clone()).appendint(deviceId.clone()).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.gameInputStrings).KEY_RELEASED.clone(); java_field }).clone());
                let mut gameKey: Option<Rc<RefCell<GameKey>>> = ({ let java_field = jcall!(GameKeyFactory::getInstance()).KEY_NUM0.clone(); java_field }).clone();
                let mut gameKeyEventSourceInterface: Option<Rc<RefCell<dyn GameKeyEventSourceInterface>>> = { let reference = (canvas).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn GameKeyEventSourceInterface, _>(&reference).expect("ClassCastException: unregistered Java interface")) };
                let mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>> = jcall!(self.gameKeyEventFactory).getInstanceForInput(gameKeyEventSourceInterface.clone(), gameKey.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
                jcall!(self.upGameKeyEventHandler).fireEvent(gameKeyEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>));
                jcall!(jcall!(self.upGameKeyEventHandler).getInstanceForDevice(deviceId.clone())).as_UpGameKeyEventHandlerBase_mut().fireEvent(gameKeyEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>));
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.gameInputStrings).ADD_KEY_EVENT.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " FormInputProcessor InputProcessor ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::InputProcessor::InputProcessorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::InputProcessor::InputProcessorDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " FormInputProcessor InputProcessor ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::InputProcessor::InputProcessorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::InputProcessor::InputProcessorDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: InputProcessor::default_struct(),
            logUtil: None,
            commonStrings: None,
            gameKeyEventFactory: None,
            downKeyEventHandler: None,
            upGameKeyEventHandler: None,
            inputFactory: None,
            platformKeyFactory: None,
            allBinaryGameCanvas: None,
        }
    }
}
impl std::ops::Deref for FormInputProcessor {
    type Target = InputProcessor;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for FormInputProcessor {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::input::InputProcessor::InputProcessorDyn for FormInputProcessor {
    fn as_InputProcessor(&self) -> &crate::org::allbinary::game::input::InputProcessor::InputProcessor { &self.base }
    fn as_InputProcessor_mut(&mut self) -> &mut crate::org::allbinary::game::input::InputProcessor::InputProcessor { &mut self.base }
    fn keyPressedByDevice(&mut self, mut keyCode: i32, mut deviceId: i32) { Self::keyPressedByDevice(self, keyCode, deviceId) }
    fn keyReleasedByDevice(&mut self, mut canvas: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>>, mut keyCode: i32, mut deviceId: i32) { Self::keyReleasedByDevice(self, canvas, keyCode, deviceId) }
}


