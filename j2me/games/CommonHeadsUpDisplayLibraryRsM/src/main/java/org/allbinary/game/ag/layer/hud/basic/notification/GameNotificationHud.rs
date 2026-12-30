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
// package org.allbinary.game.ag.layer.hud.basic.notification
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::game::graphics::hud::BasicHud::BasicHud;
use crate::org::allbinary::game::graphics::hud::BasicHudFactory::BasicHudFactory;
use crate::org::allbinary::game::layer::hud::event::GameNotificationEvent::GameNotificationEvent;
use crate::org::allbinary::game::layer::hud::event::GameNotificationListenerInterface::GameNotificationListenerInterface;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use crate::org::allbinary::graphics::color::BasicColorFactory::BasicColorFactory;
use crate::org::allbinary::logic::communication::log::ForcedLogUtil::ForcedLogUtil;
use crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObject;
use crate::org::allbinary::logic::util::event::EventStrings::EventStrings;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct GameNotificationHud {
    pub base: BasicHud,
    pub METHOD_NAME: String,
    pub lastGameNotificationEvent: Option<Rc<RefCell<GameNotificationEvent>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of GameNotificationHud
impl crate::java::lang::JavaCycles::JavaTrace for GameNotificationHud {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.lastGameNotificationEvent, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.lastGameNotificationEvent);
    }
}

pub static GameNotificationHud_NULL_GAME_NOTIFICATION: crate::JavaStatic<Option<Rc<RefCell<dyn GameNotificationHudDyn>>>> = crate::JavaStatic::new(|| GameNotificationHud::new({ let java_argument = ({ let java_field = jcall!(BasicHudFactory::getInstance()).TOPCENTER.clone(); java_field }).clone(); java_argument }, { let java_argument = ({ let java_field = jcall!(BasicHudFactory::getInstance()).HORIZONTAL.clone(); java_field }).clone(); java_argument }, 0, { let java_argument = ({ let java_field = jcall!(BasicColorFactory::getInstance()).RED.clone(); java_field }).clone(); java_argument }).map(|reference| reference as Rc<RefCell<dyn GameNotificationHudDyn>>));
impl GameNotificationListenerInterface for GameNotificationHud {
    fn onGameNotificationEvent(&mut self, mut gameNotificationEvent: Option<Rc<RefCell<GameNotificationEvent>>>) { Self::onGameNotificationEvent(self, gameNotificationEvent) }
}
impl crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface for GameNotificationHud {
    fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { Self::onEvent(self, eventObject) }
}

impl GameNotificationHud {
    

    pub fn new_struct(mut location: i32, mut direction: i32, mut bufferZone: i32, mut basicColor: Option<Rc<RefCell<BasicColor>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(location, direction, bufferZone, basicColor);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut location: i32, mut direction: i32, mut bufferZone: i32, mut basicColor: Option<Rc<RefCell<BasicColor>>>) {
        let this: &mut Self = self;
    this.base.init_struct(location.clone(), direction.clone(), bufferZone.clone(), basicColor.clone());
        this.METHOD_NAME = String::from("onGameNotificationEvent");
        this.lastGameNotificationEvent = crate::org::allbinary::game::ag::layer::hud::basic::notification::GameNotification::GameNotification_NULL_GAME_NOTIFICATION_EVENT.with(Clone::clone).clone();
        // super(...) is in the struct literal above
    }

    pub fn new(mut location: i32, mut direction: i32, mut bufferZone: i32, mut basicColor: Option<Rc<RefCell<BasicColor>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(location, direction, bufferZone, basicColor);
        this
    }
    

    pub fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) {
        ForcedLogUtil::log(({ let java_field = jcall!(EventStrings::getInstance()).PERFORMANCE_MESSAGE.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())));
    }
    

    // throws Exception
    pub fn onGameNotificationEvent(&mut self, mut gameNotificationEvent: Option<Rc<RefCell<GameNotificationEvent>>>) {
        if !match (&self.lastGameNotificationEvent, &gameNotificationEvent) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            self.lastGameNotificationEvent = gameNotificationEvent.clone();
            { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(gameNotificationEvent).getString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), self.METHOD_NAME.clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        }
        { let java_arguments = ({ let java_argument = jcall!(gameNotificationEvent).getString(); java_argument }, { let java_argument = jcall!(gameNotificationEvent).getSeconds(); java_argument }, { let java_argument = jcall!(gameNotificationEvent).getBasicColorP(); java_argument }, { let java_argument = jcall!(gameNotificationEvent).getPermanent(); java_argument },); crate::org::allbinary::game::ag::layer::hud::basic::notification::GameNotificationHud::GameNotificationHudDyn::add(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::ag::layer::hud::basic::notification::GameNotificationHud::GameNotificationHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3) };
    }
    

    pub fn add(&mut self, mut string: String, mut seconds: Option<i32>, mut basicColor: Option<Rc<RefCell<BasicColor>>>, mut permanent: Option<bool>) {
    }
    

    // throws Exception
    pub fn processTick(&mut self) {
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
    }
    

    pub fn clear(&mut self) {
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn GameNotificationListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn GameNotificationListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::layer::hud::event::GameNotificationListenerInterface::GameNotificationListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " GameNotificationHud BasicHud ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::ag::layer::hud::basic::notification::GameNotificationHud::GameNotificationHudDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::ag::layer::hud::basic::notification::GameNotificationHud::GameNotificationHudDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " GameNotificationHud BasicHud ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: BasicHud::default_struct(),
            METHOD_NAME: String::new(),
            lastGameNotificationEvent: None,
        }
    }
}
impl std::ops::Deref for GameNotificationHud {
    type Target = BasicHud;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for GameNotificationHud {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait GameNotificationHudDyn: crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn {
    fn as_GameNotificationHud(&self) -> &GameNotificationHud;
    fn as_GameNotificationHud_mut(&mut self) -> &mut GameNotificationHud;
    fn onGameNotificationEvent(&mut self, mut gameNotificationEvent: Option<Rc<RefCell<GameNotificationEvent>>>) { GameNotificationHud::onGameNotificationEvent(self.as_GameNotificationHud_mut(), gameNotificationEvent) }
    fn add(&mut self, mut string: String, mut seconds: Option<i32>, mut basicColor: Option<Rc<RefCell<BasicColor>>>, mut permanent: Option<bool>) { GameNotificationHud::add(self.as_GameNotificationHud_mut(), string, seconds, basicColor, permanent) }
    fn processTick(&mut self) { GameNotificationHud::processTick(self.as_GameNotificationHud_mut()) }
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { GameNotificationHud::paint(self.as_GameNotificationHud_mut(), graphics) }
    fn clear(&mut self) { GameNotificationHud::clear(self.as_GameNotificationHud_mut()) }
}
impl GameNotificationHudDyn for GameNotificationHud {
    fn as_GameNotificationHud(&self) -> &GameNotificationHud { self }
    fn as_GameNotificationHud_mut(&mut self) -> &mut GameNotificationHud { self }
}

impl crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn for GameNotificationHud {
    fn as_BasicHud(&self) -> &crate::org::allbinary::game::graphics::hud::BasicHud::BasicHud { &self.base }
    fn as_BasicHud_mut(&mut self) -> &mut crate::org::allbinary::game::graphics::hud::BasicHud::BasicHud { &mut self.base }
    fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { Self::onEvent(self, eventObject) }
}
impl crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface for GameNotificationHud {
    fn updateMeasurement(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::org::allbinary::game::graphics::hud::BasicHud::BasicHud::updateMeasurement(crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::as_BasicHud_mut(self), p1) }
}


