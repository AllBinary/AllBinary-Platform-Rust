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
use crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent;
use crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionForm;
use crate::org::allbinary::input::motion::gesture::observer::MotionGestureEvent::MotionGestureEvent;
use crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelper;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::java::lang::Exception::*;
use super::CommandFormInputProcessor::CommandFormInputProcessor;
use super::GameCommandCanvas::GameCommandCanvas;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ImmediateCommandFormInputProcessor {
    pub base: CommandFormInputProcessor,
    pub timeHelper: Option<Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>>,
    pub gameCommandCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::GameCommandCanvas::GameCommandCanvasDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ImmediateCommandFormInputProcessor
impl crate::java::lang::JavaCycles::JavaTrace for ImmediateCommandFormInputProcessor {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.timeHelper, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameCommandCanvas, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.timeHelper);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameCommandCanvas);
    }
}

impl crate::org::allbinary::input::motion::gesture::observer::BaseMotionGestureEventListener::BaseMotionGestureEventListener for ImmediateCommandFormInputProcessor {
    fn onMotionGestureEvent(&mut self, mut motionGestureEvent: Option<Rc<RefCell<MotionGestureEvent>>>) { Self::onMotionGestureEvent(self, motionGestureEvent) }
    fn onScrolledMotionGestureEvent(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::input::motion::gesture::observer::MotionGestureEvent::MotionGestureEvent>>>) { crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessor::onScrolledMotionGestureEvent(crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessorDyn::as_BasicMenuInputProcessor_mut(self), p1) }
}
impl crate::org::allbinary::game::input::event::DownGameKeyEventListenerInterface::DownGameKeyEventListenerInterface for ImmediateCommandFormInputProcessor {
    fn onDownGameKeyEvent(&mut self, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) { Self::onDownGameKeyEvent(self, gameKeyEvent) }
}
impl crate::org::allbinary::game::input::event::GameKeyEventListenerInterface::GameKeyEventListenerInterface for ImmediateCommandFormInputProcessor {
}
impl crate::org::allbinary::game::input::event::PressGameKeyEventListenerInterface::PressGameKeyEventListenerInterface for ImmediateCommandFormInputProcessor {
    fn onPressGameKeyEvent(&mut self, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) { Self::onPressGameKeyEvent(self, gameKeyEvent) }
}
impl crate::org::allbinary::game::input::event::UpGameKeyEventListenerInterface::UpGameKeyEventListenerInterface for ImmediateCommandFormInputProcessor {
    fn onUpGameKeyEvent(&mut self, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) { Self::onUpGameKeyEvent(self, gameKeyEvent) }
}
impl crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface for ImmediateCommandFormInputProcessor {
    fn onEvent(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput::onEvent(crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn::as_PlayerGameInput_mut(self), p1) }
}

impl ImmediateCommandFormInputProcessor {
    

    pub fn new_struct(mut gameKeyEventList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>, mut playerInputId: i32, mut gameCommandCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::GameCommandCanvas::GameCommandCanvasDyn>>>, mut form: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>>>) -> Self {
        let mut this = Self {
            base: CommandFormInputProcessor::new_struct(gameKeyEventList.clone(), playerInputId.clone(), gameCommandCanvas.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>), form.clone()),
            timeHelper: None,
            gameCommandCanvas: None,
        };
        this.timeHelper = TimeDelayHelper::new(25).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>);
        // super(...) is in the struct literal above
        this.gameCommandCanvas = gameCommandCanvas.clone();
        this
    }

    pub fn new(mut gameKeyEventList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>, mut playerInputId: i32, mut gameCommandCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::GameCommandCanvas::GameCommandCanvasDyn>>>, mut form: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(gameKeyEventList, playerInputId, gameCommandCanvas, form)))))
    }
    

    // synchronized
    pub fn onPressGameKeyEvent(&mut self, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            { let java_arguments = (gameKeyEvent.clone(),); self.base.onPressGameKeyEvent(java_arguments.0) };
            if jcall!(self.timeHelper).isTimeTNT() {
                self.processInputList();
                { let java_receiver = ({ let java_field = jcall!(self.gameCommandCanvas).as_GameCommandCanvas_mut().repaintBehavior.clone(); java_field }).clone(); let java_arguments = ({ let java_argument = self.getCanvas().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>); java_argument },); jcall!(java_receiver).onChangeRepaint(java_arguments.0); };
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.gameInputStrings).ON_PRESS_GAME_KEY.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }
    

    // synchronized
    pub fn onDownGameKeyEvent(&mut self, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            { let java_arguments = (gameKeyEvent.clone(),); self.base.onDownGameKeyEvent(java_arguments.0) };
            if jcall!(self.timeHelper).isTimeTNT() {
                self.processInputList();
                { let java_receiver = ({ let java_field = jcall!(self.gameCommandCanvas).as_GameCommandCanvas_mut().repaintBehavior.clone(); java_field }).clone(); let java_arguments = ({ let java_argument = self.getCanvas().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>); java_argument },); jcall!(java_receiver).onChangeRepaint(java_arguments.0); };
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.gameInputStrings).ON_DOWN_GAME_KEY.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }
    

    // synchronized
    pub fn onUpGameKeyEvent(&mut self, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            { let java_arguments = (gameKeyEvent.clone(),); self.base.onUpGameKeyEvent(java_arguments.0) };
            if jcall!(self.timeHelper).isTimeTNT() {
                self.processInputList();
                { let java_receiver = ({ let java_field = jcall!(self.gameCommandCanvas).as_GameCommandCanvas_mut().repaintBehavior.clone(); java_field }).clone(); let java_arguments = ({ let java_argument = self.getCanvas().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>); java_argument },); jcall!(java_receiver).onChangeRepaint(java_arguments.0); };
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.gameInputStrings).ON_UP_GAME_KEY.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn onMotionGestureEvent(&mut self, mut motionGestureEvent: Option<Rc<RefCell<MotionGestureEvent>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            { let java_arguments = (motionGestureEvent.clone(),); self.base.onMotionGestureEvent(java_arguments.0) };
            if jcall!(self.timeHelper).isTimeTNT() {
                self.processInputList();
                { let java_receiver = ({ let java_field = jcall!(self.gameCommandCanvas).as_GameCommandCanvas_mut().repaintBehavior.clone(); java_field }).clone(); let java_arguments = ({ let java_argument = self.getCanvas().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>); java_argument },); jcall!(java_receiver).onChangeRepaint(java_arguments.0); };
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("onMotionGestureEvent"), crate::java_into_object(e.clone()));
            }
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::input::motion::gesture::observer::BaseMotionGestureEventListener::BaseMotionGestureEventListener>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::input::motion::gesture::observer::BaseMotionGestureEventListener::BaseMotionGestureEventListener>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::event::DownGameKeyEventListenerInterface::DownGameKeyEventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::event::DownGameKeyEventListenerInterface::DownGameKeyEventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::event::GameKeyEventListenerInterface::GameKeyEventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::event::GameKeyEventListenerInterface::GameKeyEventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::event::PressGameKeyEventListenerInterface::PressGameKeyEventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::event::PressGameKeyEventListenerInterface::PressGameKeyEventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::event::UpGameKeyEventListenerInterface::UpGameKeyEventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::event::UpGameKeyEventListenerInterface::UpGameKeyEventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " ImmediateCommandFormInputProcessor CommandFormInputProcessor BasicMenuInputProcessor PlayerGameInput GameInput ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::displayable::canvas::CommandFormInputProcessor::CommandFormInputProcessorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::CommandFormInputProcessor::CommandFormInputProcessorDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessorDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " ImmediateCommandFormInputProcessor CommandFormInputProcessor BasicMenuInputProcessor PlayerGameInput GameInput ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::displayable::canvas::CommandFormInputProcessor::CommandFormInputProcessorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::CommandFormInputProcessor::CommandFormInputProcessorDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessorDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " ImmediateCommandFormInputProcessor CommandFormInputProcessor BasicMenuInputProcessor PlayerGameInput GameInput ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessorDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " ImmediateCommandFormInputProcessor CommandFormInputProcessor BasicMenuInputProcessor PlayerGameInput GameInput ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " ImmediateCommandFormInputProcessor CommandFormInputProcessor BasicMenuInputProcessor PlayerGameInput GameInput ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: CommandFormInputProcessor::default_struct(),
            timeHelper: None,
            gameCommandCanvas: None,
        }
    }
}
impl std::ops::Deref for ImmediateCommandFormInputProcessor {
    type Target = CommandFormInputProcessor;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ImmediateCommandFormInputProcessor {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessorDyn for ImmediateCommandFormInputProcessor {
    fn as_BasicMenuInputProcessor(&self) -> &crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessor { &self.base.base }
    fn as_BasicMenuInputProcessor_mut(&mut self) -> &mut crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessor { &mut self.base.base }
    fn onMotionGestureEvent(&mut self, mut motionGestureEvent: Option<Rc<RefCell<MotionGestureEvent>>>) { Self::onMotionGestureEvent(self, motionGestureEvent) }
    fn processInputList(&mut self) -> i32 { crate::org::allbinary::game::displayable::canvas::CommandFormInputProcessor::CommandFormInputProcessor::processInputList(crate::org::allbinary::game::displayable::canvas::CommandFormInputProcessor::CommandFormInputProcessorDyn::as_CommandFormInputProcessor_mut(self)) }
}
impl crate::org::allbinary::game::displayable::canvas::CommandFormInputProcessor::CommandFormInputProcessorDyn for ImmediateCommandFormInputProcessor {
    fn as_CommandFormInputProcessor(&self) -> &crate::org::allbinary::game::displayable::canvas::CommandFormInputProcessor::CommandFormInputProcessor { &self.base }
    fn as_CommandFormInputProcessor_mut(&mut self) -> &mut crate::org::allbinary::game::displayable::canvas::CommandFormInputProcessor::CommandFormInputProcessor { &mut self.base }
}
impl crate::org::allbinary::game::input::GameInput::GameInputDyn for ImmediateCommandFormInputProcessor {
    fn as_GameInput(&self) -> &crate::org::allbinary::game::input::GameInput::GameInput { &self.base.base.base.base }
    fn as_GameInput_mut(&mut self) -> &mut crate::org::allbinary::game::input::GameInput::GameInput { &mut self.base.base.base.base }
}
impl crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn for ImmediateCommandFormInputProcessor {
    fn as_PlayerGameInput(&self) -> &crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput { &self.base.base.base }
    fn as_PlayerGameInput_mut(&mut self) -> &mut crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput { &mut self.base.base.base }
    fn onPressGameKeyEvent(&mut self, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) { Self::onPressGameKeyEvent(self, gameKeyEvent) }
    fn onDownGameKeyEvent(&mut self, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) { Self::onDownGameKeyEvent(self, gameKeyEvent) }
    fn onUpGameKeyEvent(&mut self, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) { Self::onUpGameKeyEvent(self, gameKeyEvent) }
}


