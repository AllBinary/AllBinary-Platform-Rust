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
// package org.allbinary.game.ag.layer.hud.basic
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Font::Font;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::business::advertisement::GameAdStateFactory::GameAdStateFactory;
use crate::org::allbinary::canvas::Processor::Processor;
use crate::org::allbinary::game::GameAdState::GameAdState;
use crate::org::allbinary::game::ag::layer::hud::basic::notification::GameNotification::GameNotification;
use crate::org::allbinary::game::ag::layer::hud::basic::notification::GameNotificationHud::GameNotificationHud;
use crate::org::allbinary::game::layer::hud::event::GameNotificationEventHandler::GameNotificationEventHandler;
use crate::org::allbinary::graphics::CustomGPoint::CustomGPoint;
use crate::org::allbinary::graphics::GPoint::GPoint;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use crate::org::allbinary::graphics::displayable::DisplayInfoSingleton::DisplayInfoSingleton;
use crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::time::GameTickTimeDelayHelper::GameTickTimeDelayHelper;
use crate::org::allbinary::time::GameTickTimeDelayHelperFactory::GameTickTimeDelayHelperFactory;
use crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelper;
use crate::org::allbinary::util::CircularIndexUtil::CircularIndexUtil;
use crate::java::lang::Exception::*;
use super::SetAndRemoveProcessor::SetAndRemoveProcessor;
use super::NextUnremoveableProcessor::NextUnremoveableProcessor;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct PlayerGameNotificationHud {
    pub base: GameNotificationHud,
    pub gameTickTimeDelayHelper: Option<Rc<RefCell<GameTickTimeDelayHelper>>>,
    pub EMPTY_STRING: String,
    pub displayInfo: Option<Rc<RefCell<DisplayInfoSingleton>>>,
    pub timeDelayHelper: Option<Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>>,
    pub circularIndexUtil: Option<Rc<RefCell<CircularIndexUtil>>>,
    pub gameNotification: Option<Rc<RefCell<GameNotification>>>,
    pub permanentGameNotification: Option<Rc<RefCell<GameNotification>>>,
    pub setAndRemoveProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>>,
    pub nextUnremoveableProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>>,
    pub processor: Option<Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>>,
    pub PERMANENT_GAME_NOTIFICATION: String,
    pub lastString: String,
    pub string: String,
    pub point: Option<Rc<RefCell<CustomGPoint>>>,
    pub width: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of PlayerGameNotificationHud
impl crate::java::lang::JavaCycles::JavaTrace for PlayerGameNotificationHud {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameTickTimeDelayHelper, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.displayInfo, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.timeDelayHelper, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.circularIndexUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameNotification, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.permanentGameNotification, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.setAndRemoveProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.nextUnremoveableProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.processor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.point, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameTickTimeDelayHelper);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.displayInfo);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.timeDelayHelper);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.circularIndexUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameNotification);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.permanentGameNotification);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.setAndRemoveProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.nextUnremoveableProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.processor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.point);
    }
}

impl UpdateMyFontInterface for PlayerGameNotificationHud {
    fn updateMeasurement(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::updateMeasurement(self, graphics) }
}
impl crate::org::allbinary::game::layer::hud::event::GameNotificationListenerInterface::GameNotificationListenerInterface for PlayerGameNotificationHud {
    fn onGameNotificationEvent(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::game::layer::hud::event::GameNotificationEvent::GameNotificationEvent>>>) { crate::org::allbinary::game::ag::layer::hud::basic::notification::GameNotificationHud::GameNotificationHud::onGameNotificationEvent(crate::org::allbinary::game::ag::layer::hud::basic::notification::GameNotificationHud::GameNotificationHudDyn::as_GameNotificationHud_mut(self), p1) }
}
impl crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface for PlayerGameNotificationHud {
    fn onEvent(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { crate::org::allbinary::game::ag::layer::hud::basic::notification::GameNotificationHud::GameNotificationHud::onEvent(crate::org::allbinary::game::ag::layer::hud::basic::notification::GameNotificationHud::GameNotificationHudDyn::as_GameNotificationHud_mut(self), p1) }
}

impl PlayerGameNotificationHud {
    

    pub fn new_struct(mut location: i32, mut direction: i32, mut bufferZone: i32, mut basicColor: Option<Rc<RefCell<BasicColor>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(location, direction, bufferZone, basicColor);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut location: i32, mut direction: i32, mut bufferZone: i32, mut basicColor: Option<Rc<RefCell<BasicColor>>>) {
        let this: &mut Self = self;
    this.base.init_struct(location.clone(), direction.clone(), bufferZone.clone(), basicColor.clone());
        this.gameTickTimeDelayHelper = GameTickTimeDelayHelperFactory::getInstance();
        this.EMPTY_STRING = ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone();
        this.displayInfo = DisplayInfoSingleton::getInstance();
        this.timeDelayHelper = TimeDelayHelper::new(0).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>);
        this.gameNotification = GameNotification::new();
        this.permanentGameNotification = GameNotification::new();
        this.setAndRemoveProcessor = SetAndRemoveProcessor::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::ag::layer::hud::basic::PlayerGameNotificationHud::PlayerGameNotificationHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*this))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>);
        this.nextUnremoveableProcessor = NextUnremoveableProcessor::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::ag::layer::hud::basic::PlayerGameNotificationHud::PlayerGameNotificationHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*this))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>);
        this.processor = Processor::getInstance();
        this.PERMANENT_GAME_NOTIFICATION = String::from("Permanent Game Notification: ");
        this.lastString = ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone();
        this.string = this.EMPTY_STRING.clone();
        this.point = crate::org::allbinary::graphics::CustomGPoint::CustomGPoint_NULL_CUSTOM_POINT.with(Clone::clone).clone();
        // super(...) is in the struct literal above
        this.circularIndexUtil = { let java_value = (CircularIndexUtil::createInstance(0)).clone(); java_value };
        let mut gameNotificationEventHandler: Option<Rc<RefCell<GameNotificationEventHandler>>> = GameNotificationEventHandler::getInstance();
        { let java_arguments = (); crate::org::allbinary::logic::util::event::handler::BasicEventHandlerInterface::BasicEventHandlerInterface::removeAllListeners(jcall!(gameNotificationEventHandler)) };
        { let java_arguments = (crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*this))),); crate::org::allbinary::logic::util::event::handler::BasicEventHandlerInterface::BasicEventHandlerInterface::addListenerInterface(jcall!(gameNotificationEventHandler), java_arguments.0) };
    }

    pub fn new(mut location: i32, mut direction: i32, mut bufferZone: i32, mut basicColor: Option<Rc<RefCell<BasicColor>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(location, direction, bufferZone, basicColor);
        this
    }
    

    pub fn updateMeasurement(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            { let java_arguments = (graphics.clone(),); self.base.updateMeasurement(java_arguments.0) };
            let mut font: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>> = jcall!(graphics).getFont();
            self.width = { let java_value = (crate::javax::microedition::lcdui::Font::Font::stringWidthOnReference((font).clone(), self.string.clone())).clone(); java_value };
            jcall!(self.processor).process();
            self.processor = { let java_value = (Processor::getInstance()).clone(); java_value };
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
            let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
            jcall!(logUtil).put(({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).UPDATE.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn getPoint(&mut self, mut x: i32, mut y: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> {
        self.point = { let java_value = (CustomGPoint::getInstance3(0, 0)).clone(); java_value };
        jcall!(self.point).setX(x.clone());
        jcall!(self.point).setY(y.clone());
        return self.point.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>);
    }
    

    pub fn add(&mut self, mut string: String, mut seconds: Option<i32>, mut basicColor: Option<Rc<RefCell<BasicColor>>>, mut permanent: Option<bool>) {
        if permanent.unwrap() {
            if self.lastString != string {
                self.lastString = string.clone();
                { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(self.PERMANENT_GAME_NOTIFICATION.clone()).append(string.clone()).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).ADD.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
            }
            jcall!(self.permanentGameNotification).add(string.clone(), seconds.clone(), basicColor.clone());
            { let java_receiver = self.circularIndexUtil.clone(); let java_arguments = ({ let java_argument = jcall!(self.permanentGameNotification).getSize(); java_argument },); jcall!(java_receiver).setSize(java_arguments.0); };
        } else {
            jcall!(self.gameNotification).add(string.clone(), seconds.clone(), basicColor.clone());
        }
    }
    

    // throws Exception
    pub fn processTick(&mut self) {
        if jcall!(self.timeDelayHelper).isTime(({ let java_field = jcall!(self.gameTickTimeDelayHelper).startTime.clone(); java_field }).clone()) {
            let mut gameAdState: Option<Rc<RefCell<GameAdState>>> = jcall!(GameAdStateFactory::getInstance()).getCurrentInstance();
            if { let java_receiver = gameAdState.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::getLocation(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::ag::layer::hud::basic::PlayerGameNotificationHud::PlayerGameNotificationHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); let java_result = jcall!(java_receiver).isShowingAtLocation(java_arguments.0); java_result } {
                self.offsetY = -54;
            } else {
                self.offsetY = 0;
            }
            if jcall!(self.gameNotification).getSize() > 0 {
                { let java_arguments = (); crate::org::allbinary::game::ag::layer::hud::basic::PlayerGameNotificationHud::PlayerGameNotificationHudDyn::setAndRemove(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::ag::layer::hud::basic::PlayerGameNotificationHud::PlayerGameNotificationHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
            } else if jcall!(self.permanentGameNotification).getSize() > 0 {
                { let java_arguments = (); crate::org::allbinary::game::ag::layer::hud::basic::PlayerGameNotificationHud::PlayerGameNotificationHudDyn::setNextUnremoveable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::ag::layer::hud::basic::PlayerGameNotificationHud::PlayerGameNotificationHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
            } else {
                self.string = self.EMPTY_STRING.clone();
            }
        }
    }
    

    // throws Exception
    pub fn setAndRemove(&mut self) {
        self.string = { let java_value = ({ let java_object = (jcall!(({ let java_field = jcall!(self.gameNotification).stringList.clone(); java_field })).removeAt(0)).clone(); java_object.map(|object| object.borrow().downcast_ref::<String>().cloned().expect("ClassCastException: not a String")).unwrap_or_default() }).clone(); java_value };
        self.processor = self.setAndRemoveProcessor.clone();
        self.myFontProcessor = { let java_value = (self.updateMyFontProcessor).clone(); java_value }.clone();
    }
    

    // throws Exception
    pub fn setAndRemoveProcess(&mut self) {
        { let java_arguments = ((jcall!(self.displayInfo).getLastWidth() - self.width) >> 1,); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::setX(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::ag::layer::hud::basic::PlayerGameNotificationHud::PlayerGameNotificationHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        { let java_receiver = self.point.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::getX(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::ag::layer::hud::basic::PlayerGameNotificationHud::PlayerGameNotificationHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); jcall!(java_receiver).setX(java_arguments.0); };
        { let java_receiver = self.point.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::getY(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::ag::layer::hud::basic::PlayerGameNotificationHud::PlayerGameNotificationHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); jcall!(java_receiver).setY(java_arguments.0); };
        let mut time: Option<i32> = { let java_object = (jcall!(({ let java_field = jcall!(self.gameNotification).timeList.clone(); java_field })).removeAt(0)).clone(); java_object.as_ref().map(|object| { let object = object.borrow(); object.downcast_ref::<i32>().copied().or_else(|| object.downcast_ref::<Option<i32>>().copied().flatten()).expect("ClassCastException") }) };
        let mut iTime: i32 = ((time).unwrap() as i32) * 1000;
        if iTime == 0 {
            iTime = 500;
        }
        jcall!(self.timeDelayHelper).as_TimeDelayHelper_mut().delay = iTime.clone();
        { let java_arguments = ({ let java_object = (jcall!(({ let java_field = jcall!(self.gameNotification).colorList.clone(); java_field })).removeAt(0)).clone(); java_object.as_ref().and_then(|object| { let boxed = object.borrow(); boxed.downcast_ref::<Option<Rc<RefCell<BasicColor>>>>().expect("ClassCastException").clone() }) },); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::setBasicColorP(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::ag::layer::hud::basic::PlayerGameNotificationHud::PlayerGameNotificationHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
    }
    

    // throws Exception
    pub fn setNextUnremoveable(&mut self) {
        let mut index: i32 = jcall!(self.circularIndexUtil).getIndex();
        self.string = { let java_value = ({ let java_object = (jcall!(({ let java_field = jcall!(self.permanentGameNotification).stringList.clone(); java_field })).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); java_object.map(|object| object.borrow().downcast_ref::<String>().cloned().expect("ClassCastException: not a String")).unwrap_or_default() }).clone(); java_value };
        self.processor = self.nextUnremoveableProcessor.clone();
        self.myFontProcessor = { let java_value = (self.updateMyFontProcessor).clone(); java_value }.clone();
    }
    

    // throws Exception
    pub fn setNextUnremoveableProcess(&mut self) {
        let mut index: i32 = jcall!(self.circularIndexUtil).getIndex();
        { let java_arguments = ((jcall!(self.displayInfo).getLastWidth() - self.width) >> 1,); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::setX(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::ag::layer::hud::basic::PlayerGameNotificationHud::PlayerGameNotificationHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        { let java_receiver = self.point.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::getX(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::ag::layer::hud::basic::PlayerGameNotificationHud::PlayerGameNotificationHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); jcall!(java_receiver).setX(java_arguments.0); };
        { let java_receiver = self.point.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::getY(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::ag::layer::hud::basic::PlayerGameNotificationHud::PlayerGameNotificationHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); jcall!(java_receiver).setY(java_arguments.0); };
        let mut time: Option<i32> = { let java_object = (jcall!(({ let java_field = jcall!(self.permanentGameNotification).timeList.clone(); java_field })).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); java_object.as_ref().map(|object| { let object = object.borrow(); object.downcast_ref::<i32>().copied().or_else(|| object.downcast_ref::<Option<i32>>().copied().flatten()).expect("ClassCastException") }) };
        jcall!(self.timeDelayHelper).as_TimeDelayHelper_mut().delay = ((time).unwrap() as i32) * 1000;
        { let java_arguments = ({ let java_object = (jcall!(({ let java_field = jcall!(self.permanentGameNotification).colorList.clone(); java_field })).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); java_object.as_ref().and_then(|object| { let boxed = object.borrow(); boxed.downcast_ref::<Option<Rc<RefCell<BasicColor>>>>().expect("ClassCastException").clone() }) },); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::setBasicColorP(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::ag::layer::hud::basic::PlayerGameNotificationHud::PlayerGameNotificationHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        jcall!(self.circularIndexUtil).next();
    }
    

    pub fn clear(&mut self) {
        jcall!(self.gameNotification).clear();
        jcall!(self.permanentGameNotification).clear();
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        { if self.myFontProcessor.as_ref().is_some_and(|current| { let processor = current.borrow(); let any: &dyn std::any::Any = &*processor; any.downcast_ref::<crate::org::allbinary::graphics::font::UpdateMyFontProcessor::UpdateMyFontProcessor>().and_then(|p| p.updateMeasurementProcessor.as_ref()).is_some_and(|target| crate::java::lang::JavaSelf::java_self_object_address(target.as_ptr() as *const () as usize) == crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*self))) }) { crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface::updateMeasurement(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*self)), self), graphics.clone()); } else { jcall!(self.myFontProcessor).process(graphics.clone()); } };
        { let java_arguments = (graphics.clone(), self.string.clone(),); self.base.paintString(java_arguments.0, java_arguments.1) };
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn UpdateMyFontInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::layer::hud::event::GameNotificationListenerInterface::GameNotificationListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::layer::hud::event::GameNotificationListenerInterface::GameNotificationListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " PlayerGameNotificationHud GameNotificationHud BasicHud ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::ag::layer::hud::basic::PlayerGameNotificationHud::PlayerGameNotificationHudDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::ag::layer::hud::basic::PlayerGameNotificationHud::PlayerGameNotificationHudDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::ag::layer::hud::basic::notification::GameNotificationHud::GameNotificationHudDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::ag::layer::hud::basic::notification::GameNotificationHud::GameNotificationHudDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " PlayerGameNotificationHud GameNotificationHud BasicHud ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::ag::layer::hud::basic::notification::GameNotificationHud::GameNotificationHudDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::ag::layer::hud::basic::notification::GameNotificationHud::GameNotificationHudDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " PlayerGameNotificationHud GameNotificationHud BasicHud ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: GameNotificationHud::default_struct(),
            gameTickTimeDelayHelper: None,
            EMPTY_STRING: String::new(),
            displayInfo: None,
            timeDelayHelper: None,
            circularIndexUtil: None,
            gameNotification: None,
            permanentGameNotification: None,
            setAndRemoveProcessor: None,
            nextUnremoveableProcessor: None,
            processor: None,
            PERMANENT_GAME_NOTIFICATION: String::new(),
            lastString: String::new(),
            string: String::new(),
            point: None,
            width: 0,
        }
    }
}
impl std::ops::Deref for PlayerGameNotificationHud {
    type Target = GameNotificationHud;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for PlayerGameNotificationHud {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait PlayerGameNotificationHudDyn: crate::org::allbinary::game::ag::layer::hud::basic::notification::GameNotificationHud::GameNotificationHudDyn {
    fn as_PlayerGameNotificationHud(&self) -> &PlayerGameNotificationHud;
    fn as_PlayerGameNotificationHud_mut(&mut self) -> &mut PlayerGameNotificationHud;
    fn setAndRemove(&mut self) { PlayerGameNotificationHud::setAndRemove(self.as_PlayerGameNotificationHud_mut()) }
    fn setAndRemoveProcess(&mut self) { PlayerGameNotificationHud::setAndRemoveProcess(self.as_PlayerGameNotificationHud_mut()) }
    fn setNextUnremoveable(&mut self) { PlayerGameNotificationHud::setNextUnremoveable(self.as_PlayerGameNotificationHud_mut()) }
    fn setNextUnremoveableProcess(&mut self) { PlayerGameNotificationHud::setNextUnremoveableProcess(self.as_PlayerGameNotificationHud_mut()) }
}
impl PlayerGameNotificationHudDyn for PlayerGameNotificationHud {
    fn as_PlayerGameNotificationHud(&self) -> &PlayerGameNotificationHud { self }
    fn as_PlayerGameNotificationHud_mut(&mut self) -> &mut PlayerGameNotificationHud { self }
}

impl crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn for PlayerGameNotificationHud {
    fn as_BasicHud(&self) -> &crate::org::allbinary::game::graphics::hud::BasicHud::BasicHud { &self.base.base }
    fn as_BasicHud_mut(&mut self) -> &mut crate::org::allbinary::game::graphics::hud::BasicHud::BasicHud { &mut self.base.base }
    fn onEvent(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { crate::org::allbinary::game::ag::layer::hud::basic::notification::GameNotificationHud::GameNotificationHud::onEvent(crate::org::allbinary::game::ag::layer::hud::basic::notification::GameNotificationHud::GameNotificationHudDyn::as_GameNotificationHud_mut(self), p1) }
    fn getPoint(&mut self, mut x: i32, mut y: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> { Self::getPoint(self, x, y) }
}
impl crate::org::allbinary::game::ag::layer::hud::basic::notification::GameNotificationHud::GameNotificationHudDyn for PlayerGameNotificationHud {
    fn as_GameNotificationHud(&self) -> &crate::org::allbinary::game::ag::layer::hud::basic::notification::GameNotificationHud::GameNotificationHud { &self.base }
    fn as_GameNotificationHud_mut(&mut self) -> &mut crate::org::allbinary::game::ag::layer::hud::basic::notification::GameNotificationHud::GameNotificationHud { &mut self.base }
    fn add(&mut self, mut string: String, mut seconds: Option<i32>, mut basicColor: Option<Rc<RefCell<BasicColor>>>, mut permanent: Option<bool>) { Self::add(self, string, seconds, basicColor, permanent) }
    fn processTick(&mut self) { Self::processTick(self) }
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
    fn clear(&mut self) { Self::clear(self) }
}


