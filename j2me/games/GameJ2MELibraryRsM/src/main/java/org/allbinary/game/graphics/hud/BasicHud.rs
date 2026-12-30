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
// package org.allbinary.game.graphics.hud
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::J2MEUtil::J2MEUtil;
use crate::org::allbinary::graphics::Anchor::Anchor;
use crate::org::allbinary::graphics::GPoint::GPoint;
use crate::org::allbinary::graphics::PointFactory::PointFactory;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use crate::org::allbinary::graphics::color::BasicColorFactory::BasicColorFactory;
use crate::org::allbinary::graphics::color::BasicColorSetUtil::BasicColorSetUtil;
use crate::org::allbinary::graphics::displayable::CanvasStrings::CanvasStrings;
use crate::org::allbinary::graphics::displayable::DisplayInfoSingleton::DisplayInfoSingleton;
use crate::org::allbinary::graphics::displayable::event::DisplayChangeEvent::DisplayChangeEvent;
use crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessor;
use crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface;
use crate::org::allbinary::graphics::font::UpdateMyFontProcessor::UpdateMyFontProcessor;
use crate::org::allbinary::logic::communication::log::ForcedLogUtil::ForcedLogUtil;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObject;
use crate::org::allbinary::logic::util::event::EventStrings::EventStrings;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Exception::*;
use super::HudGraphicsPosition::HudGraphicsPosition;
use super::BasicHudFactory::BasicHudFactory;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BasicHud {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub canvasStrings: Option<Rc<RefCell<CanvasStrings>>>,
    pub basicSetColorUtil: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::color::BasicColorSetUtil::BasicColorSetUtilDyn>>>,
    pub displayInfo: Option<Rc<RefCell<DisplayInfoSingleton>>>,
    pub updateMyFontProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessorDyn>>>,
    pub myFontProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessorDyn>>>,
    pub location: i32,
    pub direction: i32,
    pub bufferZone: i32,
    pub bufferZoneY: i32,
    pub hudGraphicsPosition: Option<Rc<RefCell<HudGraphicsPosition>>>,
    pub x: i32,
    pub y: i32,
    pub basicColor: Option<Rc<RefCell<BasicColor>>>,
    pub color: i32,
    pub updateMaxWidth: i32,
    pub updateMaxHeight: i32,
    pub offsetY: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BasicHud
impl crate::java::lang::JavaCycles::JavaTrace for BasicHud {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.canvasStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.basicSetColorUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.displayInfo, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.updateMyFontProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.myFontProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.hudGraphicsPosition, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.basicColor, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.canvasStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.basicSetColorUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.displayInfo);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.updateMyFontProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.myFontProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.hudGraphicsPosition);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.basicColor);
    }
}

impl UpdateMyFontInterface for BasicHud {
    fn updateMeasurement(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::updateMeasurement(self, graphics) }
}

impl BasicHud {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut location: i32, mut direction: i32, mut bufferZone: i32, mut basicColor: Option<Rc<RefCell<BasicColor>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(location, direction, bufferZone, basicColor);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut location: i32, mut direction: i32, mut bufferZone: i32, mut basicColor: Option<Rc<RefCell<BasicColor>>>) {
        let this: &mut Self = self;
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.canvasStrings = CanvasStrings::getInstance();
        this.basicSetColorUtil = BasicColorSetUtil::getInstance();
        this.displayInfo = DisplayInfoSingleton::getInstance();
        this.updateMyFontProcessor = UpdateMyFontProcessor::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*this)))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessorDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessorDyn>>);
        this.myFontProcessor = this.updateMyFontProcessor.clone();
        this.hudGraphicsPosition = crate::org::allbinary::game::graphics::hud::HudGraphicsPosition::HudGraphicsPosition_NULL_HUD_GRAPHICS_POSITION.with(Clone::clone).clone();
        this.basicColor = ({ let java_field = jcall!(BasicColorFactory::getInstance()).BLACK.clone(); java_field }).clone();
        { let java_arguments = (location.clone(),); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::setLocation(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0) };
        { let java_arguments = (direction.clone(),); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::setDirection(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0) };
        { let java_arguments = (bufferZone.clone(),); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::setBufferZone(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0) };
        { let java_arguments = (({ let java_field = jcall!(DisplayInfoSingleton::getInstance()).displayChangeEvent.clone(); java_field }).clone(),); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::onDisplayChangeEvent(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0) };
        { let java_arguments = (basicColor.clone(),); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::setBasicColorP(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0) };
        this.color = { let java_value = (jcall!(basicColor).intValue()).clone(); java_value };
    }

    pub fn new(mut location: i32, mut direction: i32, mut bufferZone: i32, mut basicColor: Option<Rc<RefCell<BasicColor>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(location, direction, bufferZone, basicColor);
        this
    }
    

    pub fn updateMeasurement(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.hudGraphicsPosition = { let java_value = ({ let java_arguments = ({ let java_argument = jcall!(self.displayInfo).getLastWidth(); java_argument }, { let java_argument = jcall!(self.displayInfo).getLastHeight(); java_argument }, self.updateMaxWidth.clone(), self.updateMaxHeight.clone(),); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::getHudGraphicsPositionWH(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3) }).clone(); java_value };
            self.x = { let java_value = (jcall!({ let receiver = jcall!(self.hudGraphicsPosition).getPoint(); receiver }).getX()).clone(); java_value };
            { let java_arguments = ({ let java_argument = jcall!({ let receiver = jcall!(self.hudGraphicsPosition).getPoint(); receiver }).getY(); java_argument },); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::setY(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
            jcall!(self.logUtil).put(({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.canvasStrings).ON_DISPLAY_CHANGE_EVENT.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
        self.myFontProcessor = { let java_value = (MyFontProcessor::getInstance()).clone(); java_value };
    }
    

    pub fn getLocation(&mut self) -> i32 {
        return self.location.clone();
    }
    

    pub fn getDirection(&mut self) -> i32 {
        return self.direction.clone();
    }
    

    // throws Exception
    pub fn getHudGraphicsPositionWH(&mut self, mut width: i32, mut height: i32, mut maxWidth: i32, mut maxHeight: i32) -> Option<Rc<RefCell<HudGraphicsPosition>>> {
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut anchor: i32 = 0;
        let mut basicHudFactory: Option<Rc<RefCell<BasicHudFactory>>> = BasicHudFactory::getInstance();
        if ({ let java_field = jcall!(basicHudFactory).BOTTOMLEFT.clone(); java_field }) == { let java_arguments = (); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::getLocation(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } {
            x = self.bufferZone + 2;
            y = height - maxHeight - self.bufferZone;
            anchor = { let java_value = (crate::javax::microedition::lcdui::Graphics::Graphics_BOTTOM.with(Clone::clone) & crate::javax::microedition::lcdui::Graphics::Graphics_LEFT.with(Clone::clone)).clone(); java_value };
        } else if ({ let java_field = jcall!(basicHudFactory).BOTTOMRIGHT.clone(); java_field }) == { let java_arguments = (); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::getLocation(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } {
            x = width - maxWidth;
            y = height - maxHeight - self.bufferZone;
            anchor = { let java_value = (crate::javax::microedition::lcdui::Graphics::Graphics_BOTTOM.with(Clone::clone) & crate::javax::microedition::lcdui::Graphics::Graphics_RIGHT.with(Clone::clone)).clone(); java_value };
        } else if ({ let java_field = jcall!(basicHudFactory).TOPLEFT.clone(); java_field }) == { let java_arguments = (); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::getLocation(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } {
            x = self.bufferZone + 2;
            y = self.bufferZoneY.clone();
            anchor = { let java_value = (unsafe { crate::org::allbinary::graphics::Anchor::Anchor_TOP_LEFT.clone() }).clone(); java_value }.clone();
        } else if ({ let java_field = jcall!(basicHudFactory).TOPRIGHT.clone(); java_field }) == { let java_arguments = (); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::getLocation(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } {
            x = width - maxWidth;
            y = self.bufferZoneY.clone();
            anchor = { let java_value = (crate::javax::microedition::lcdui::Graphics::Graphics_TOP.with(Clone::clone) & crate::javax::microedition::lcdui::Graphics::Graphics_RIGHT.with(Clone::clone)).clone(); java_value };
        } else if ({ let java_field = jcall!(basicHudFactory).TOPCENTER.clone(); java_field }) == { let java_arguments = (); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::getLocation(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } {
            x = ((width - maxWidth) / 2);
            y = self.bufferZoneY.clone();
            anchor = { let java_value = (crate::javax::microedition::lcdui::Graphics::Graphics_TOP.with(Clone::clone) & crate::javax::microedition::lcdui::Graphics::Graphics_HCENTER.with(Clone::clone)).clone(); java_value };
        } else if ({ let java_field = jcall!(basicHudFactory).BOTTOMCENTER.clone(); java_field }) == { let java_arguments = (); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::getLocation(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } {
            x = ((width - maxWidth) / 2);
            y = height - maxHeight - self.bufferZone;
            anchor = { let java_value = (crate::javax::microedition::lcdui::Graphics::Graphics_BOTTOM.with(Clone::clone) & crate::javax::microedition::lcdui::Graphics::Graphics_HCENTER.with(Clone::clone)).clone(); java_value };
        } else if ({ let java_field = jcall!(basicHudFactory).ABSOLUTE.clone(); java_field }) == { let java_arguments = (); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::getLocation(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } {
            x = maxHeight.clone();
            y = maxWidth.clone();
            anchor = 0;
        }
        return HudGraphicsPosition::new({ let java_argument = { let java_arguments = (x.clone(), y.clone(),); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::getPoint(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1) }; java_argument }, anchor.clone());
    }
    

    pub fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) {
        ForcedLogUtil::log(({ let java_field = jcall!(EventStrings::getInstance()).PERFORMANCE_MESSAGE.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())));
    }
    

    pub fn onDisplayChangeEvent(&mut self, mut displayChangeEvent: Option<Rc<RefCell<DisplayChangeEvent>>>) {
        self.myFontProcessor = self.updateMyFontProcessor.clone();
    }
    

    pub fn getPoint(&mut self, mut x: i32, mut y: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> {
        return jcall!(PointFactory::getInstance()).createXY(x.clone(), y.clone());
    }
    

    pub fn getBufferZone(&mut self) -> i32 {
        return self.bufferZone.clone();
    }
    

    pub fn setBufferZone(&mut self, mut bufferZone: i32) {
        self.bufferZone = bufferZone.clone();
        if J2MEUtil::isHTML() {
            self.bufferZoneY = self.bufferZone.clone();
        } else {
            self.bufferZoneY = self.bufferZone + 5;
        }
    }
    

    pub fn setLocation(&mut self, mut location: i32) {
        self.location = location.clone();
    }
    

    pub fn setDirection(&mut self, mut direction: i32) {
        self.direction = direction.clone();
    }
    

    pub fn getHudGraphicsPosition(&mut self) -> Option<Rc<RefCell<HudGraphicsPosition>>> {
        return self.hudGraphicsPosition.clone();
    }
    

    pub fn getColor(&mut self) -> i32 {
        return self.color.clone();
    }
    

    pub fn getX(&mut self) -> i32 {
        return self.x.clone();
    }
    

    pub fn setX(&mut self, mut x: i32) {
        self.x = x.clone();
    }
    

    pub fn setBasicColorP(&mut self, mut basicColor: Option<Rc<RefCell<BasicColor>>>) {
        self.basicColor = basicColor.clone();
    }
    

    pub fn getBasicColorP(&mut self) -> Option<Rc<RefCell<BasicColor>>> {
        return self.basicColor.clone();
    }
    

    pub fn setY(&mut self, mut y: i32) {
        self.y = y.clone();
    }
    

    pub fn getY(&mut self) -> i32 {
        return self.y.clone();
    }
    

    pub fn paintSSO(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut string: String, mut string2: String, mut offset: i32) {
        { if matches!((&self.myFontProcessor,&self.updateMyFontProcessor),(Some(current),Some(update)) if std::ptr::addr_eq(Rc::as_ptr(current),Rc::as_ptr(update))) { crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface::updateMeasurement(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*self)), self), graphics.clone()); } else { jcall!(self.myFontProcessor).process(graphics.clone()); } };
        { let java_receiver = self.basicSetColorUtil.clone(); let java_arguments = (graphics.clone(), { let java_argument = { let java_arguments = (); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::getBasicColorP(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); jcall!(java_receiver).setBasicColorP(java_arguments.0, java_arguments.1); };
        { let java_receiver = graphics.clone(); let java_arguments = (string.clone(), self.x.clone(), { let java_argument = { let java_arguments = (); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::getY(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument }, { let java_argument = jcall!(self.hudGraphicsPosition).getAnchor(); java_argument },); jcall!(java_receiver).drawString(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3); };
        { let java_receiver = graphics.clone(); let java_arguments = (string2.clone(), self.x + offset, { let java_argument = { let java_arguments = (); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::getY(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument }, { let java_argument = jcall!(self.hudGraphicsPosition).getAnchor(); java_argument },); jcall!(java_receiver).drawString(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3); };
    }
    

    pub fn paintSSOO(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut string: String, mut string2: String, mut offset: i32, mut offset2: i32) {
        { if matches!((&self.myFontProcessor,&self.updateMyFontProcessor),(Some(current),Some(update)) if std::ptr::addr_eq(Rc::as_ptr(current),Rc::as_ptr(update))) { crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface::updateMeasurement(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*self)), self), graphics.clone()); } else { jcall!(self.myFontProcessor).process(graphics.clone()); } };
        { let java_receiver = graphics.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::getColor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); jcall!(java_receiver).setColor(java_arguments.0); };
        { let java_receiver = graphics.clone(); let java_arguments = (string.clone(), self.x + offset, { let java_argument = { let java_arguments = (); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::getY(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument }, { let java_argument = jcall!(self.hudGraphicsPosition).getAnchor(); java_argument },); jcall!(java_receiver).drawString(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3); };
        { let java_receiver = graphics.clone(); let java_arguments = (string2.clone(), self.x + offset2, { let java_argument = { let java_arguments = (); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::getY(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument }, { let java_argument = jcall!(self.hudGraphicsPosition).getAnchor(); java_argument },); jcall!(java_receiver).drawString(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3); };
    }
    

    pub fn paintDXY(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut charArray: Vec<char>, mut offset: i32, mut len: i32, mut charArray2: Vec<char>, mut offset2: i32, mut len2: i32, mut xOffset: i32, mut xOffset2: i32) {
        { if matches!((&self.myFontProcessor,&self.updateMyFontProcessor),(Some(current),Some(update)) if std::ptr::addr_eq(Rc::as_ptr(current),Rc::as_ptr(update))) { crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface::updateMeasurement(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*self)), self), graphics.clone()); } else { jcall!(self.myFontProcessor).process(graphics.clone()); } };
        { let java_receiver = self.basicSetColorUtil.clone(); let java_arguments = (graphics.clone(), { let java_argument = { let java_arguments = (); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::getBasicColorP(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); jcall!(java_receiver).setBasicColorP(java_arguments.0, java_arguments.1); };
        let mut y: i32 = { let java_arguments = (); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::getY(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        { let java_receiver = graphics.clone(); let java_arguments = (charArray.clone(), offset.clone(), len.clone(), self.x + xOffset, y.clone(), { let java_argument = jcall!(self.hudGraphicsPosition).getAnchor(); java_argument },); jcall!(java_receiver).drawChars(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3, java_arguments.4, java_arguments.5); };
        { let java_receiver = graphics.clone(); let java_arguments = (charArray2.clone(), offset2.clone(), len2.clone(), self.x + xOffset2, y.clone(), { let java_argument = jcall!(self.hudGraphicsPosition).getAnchor(); java_argument },); jcall!(java_receiver).drawChars(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3, java_arguments.4, java_arguments.5); };
    }
    

    pub fn paintDX(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut charArray: Vec<char>, mut offset: i32, mut len: i32, mut charArray2: Vec<char>, mut offset2: i32, mut len2: i32, mut xOffset: i32) {
        { if matches!((&self.myFontProcessor,&self.updateMyFontProcessor),(Some(current),Some(update)) if std::ptr::addr_eq(Rc::as_ptr(current),Rc::as_ptr(update))) { crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface::updateMeasurement(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*self)), self), graphics.clone()); } else { jcall!(self.myFontProcessor).process(graphics.clone()); } };
        { let java_receiver = self.basicSetColorUtil.clone(); let java_arguments = (graphics.clone(), { let java_argument = { let java_arguments = (); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::getBasicColorP(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); jcall!(java_receiver).setBasicColorP(java_arguments.0, java_arguments.1); };
        let mut y: i32 = { let java_arguments = (); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::getY(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        { let java_receiver = graphics.clone(); let java_arguments = (charArray.clone(), offset.clone(), len.clone(), self.x.clone(), y.clone(), { let java_argument = jcall!(self.hudGraphicsPosition).getAnchor(); java_argument },); jcall!(java_receiver).drawChars(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3, java_arguments.4, java_arguments.5); };
        { let java_receiver = graphics.clone(); let java_arguments = (charArray2.clone(), offset2.clone(), len2.clone(), self.x + xOffset, y.clone(), { let java_argument = jcall!(self.hudGraphicsPosition).getAnchor(); java_argument },); jcall!(java_receiver).drawChars(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3, java_arguments.4, java_arguments.5); };
    }
    

    pub fn paintOffsetAndLength(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut charArray: Vec<char>, mut offset: i32, mut len: i32) {
        { if matches!((&self.myFontProcessor,&self.updateMyFontProcessor),(Some(current),Some(update)) if std::ptr::addr_eq(Rc::as_ptr(current),Rc::as_ptr(update))) { crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface::updateMeasurement(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*self)), self), graphics.clone()); } else { jcall!(self.myFontProcessor).process(graphics.clone()); } };
        { let java_receiver = self.basicSetColorUtil.clone(); let java_arguments = (graphics.clone(), { let java_argument = { let java_arguments = (); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::getBasicColorP(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); jcall!(java_receiver).setBasicColorP(java_arguments.0, java_arguments.1); };
        let mut y: i32 = { let java_arguments = (); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::getY(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        { let java_receiver = graphics.clone(); let java_arguments = (charArray.clone(), offset.clone(), len.clone(), self.x.clone(), y.clone(), { let java_argument = jcall!(self.hudGraphicsPosition).getAnchor(); java_argument },); jcall!(java_receiver).drawChars(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3, java_arguments.4, java_arguments.5); };
    }
    

    pub fn paintString(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut string: String) {
        { if matches!((&self.myFontProcessor,&self.updateMyFontProcessor),(Some(current),Some(update)) if std::ptr::addr_eq(Rc::as_ptr(current),Rc::as_ptr(update))) { crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface::updateMeasurement(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*self)), self), graphics.clone()); } else { jcall!(self.myFontProcessor).process(graphics.clone()); } };
        { let java_receiver = self.basicSetColorUtil.clone(); let java_arguments = (graphics.clone(), { let java_argument = { let java_arguments = (); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::getBasicColorP(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); jcall!(java_receiver).setBasicColorP(java_arguments.0, java_arguments.1); };
        let mut y: i32 = { let java_arguments = (); crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::getY(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } + self.offsetY;
        { let java_receiver = graphics.clone(); let java_arguments = (string.clone(), self.x.clone(), y.clone(), { let java_argument = jcall!(self.hudGraphicsPosition).getAnchor(); java_argument },); jcall!(java_receiver).drawString(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3); };
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn UpdateMyFontInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " BasicHud ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            commonStrings: None,
            canvasStrings: None,
            basicSetColorUtil: None,
            displayInfo: None,
            updateMyFontProcessor: None,
            myFontProcessor: None,
            location: 0,
            direction: 0,
            bufferZone: 0,
            bufferZoneY: 0,
            hudGraphicsPosition: None,
            x: 0,
            y: 0,
            basicColor: None,
            color: 0,
            updateMaxWidth: 0,
            updateMaxHeight: 0,
            offsetY: 0,
        }
    }
}
pub trait BasicHudDyn: std::any::Any + crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface {
    fn as_BasicHud(&self) -> &BasicHud;
    fn as_BasicHud_mut(&mut self) -> &mut BasicHud;
    fn getLocation(&mut self) -> i32 { BasicHud::getLocation(self.as_BasicHud_mut()) }
    fn getDirection(&mut self) -> i32 { BasicHud::getDirection(self.as_BasicHud_mut()) }
    fn getHudGraphicsPositionWH(&mut self, mut width: i32, mut height: i32, mut maxWidth: i32, mut maxHeight: i32) -> Option<Rc<RefCell<HudGraphicsPosition>>> { BasicHud::getHudGraphicsPositionWH(self.as_BasicHud_mut(), width, height, maxWidth, maxHeight) }
    fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { BasicHud::onEvent(self.as_BasicHud_mut(), eventObject) }
    fn onDisplayChangeEvent(&mut self, mut displayChangeEvent: Option<Rc<RefCell<DisplayChangeEvent>>>) { BasicHud::onDisplayChangeEvent(self.as_BasicHud_mut(), displayChangeEvent) }
    fn getPoint(&mut self, mut x: i32, mut y: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> { BasicHud::getPoint(self.as_BasicHud_mut(), x, y) }
    fn getBufferZone(&mut self) -> i32 { BasicHud::getBufferZone(self.as_BasicHud_mut()) }
    fn setBufferZone(&mut self, mut bufferZone: i32) { BasicHud::setBufferZone(self.as_BasicHud_mut(), bufferZone) }
    fn setLocation(&mut self, mut location: i32) { BasicHud::setLocation(self.as_BasicHud_mut(), location) }
    fn setDirection(&mut self, mut direction: i32) { BasicHud::setDirection(self.as_BasicHud_mut(), direction) }
    fn getHudGraphicsPosition(&mut self) -> Option<Rc<RefCell<HudGraphicsPosition>>> { BasicHud::getHudGraphicsPosition(self.as_BasicHud_mut()) }
    fn getColor(&mut self) -> i32 { BasicHud::getColor(self.as_BasicHud_mut()) }
    fn getX(&mut self) -> i32 { BasicHud::getX(self.as_BasicHud_mut()) }
    fn setX(&mut self, mut x: i32) { BasicHud::setX(self.as_BasicHud_mut(), x) }
    fn setBasicColorP(&mut self, mut basicColor: Option<Rc<RefCell<BasicColor>>>) { BasicHud::setBasicColorP(self.as_BasicHud_mut(), basicColor) }
    fn getBasicColorP(&mut self) -> Option<Rc<RefCell<BasicColor>>> { BasicHud::getBasicColorP(self.as_BasicHud_mut()) }
    fn setY(&mut self, mut y: i32) { BasicHud::setY(self.as_BasicHud_mut(), y) }
    fn getY(&mut self) -> i32 { BasicHud::getY(self.as_BasicHud_mut()) }
    fn paintSSO(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut string: String, mut string2: String, mut offset: i32) { BasicHud::paintSSO(self.as_BasicHud_mut(), graphics, string, string2, offset) }
    fn paintSSOO(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut string: String, mut string2: String, mut offset: i32, mut offset2: i32) { BasicHud::paintSSOO(self.as_BasicHud_mut(), graphics, string, string2, offset, offset2) }
    fn paintDXY(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut charArray: Vec<char>, mut offset: i32, mut len: i32, mut charArray2: Vec<char>, mut offset2: i32, mut len2: i32, mut xOffset: i32, mut xOffset2: i32) { BasicHud::paintDXY(self.as_BasicHud_mut(), graphics, charArray, offset, len, charArray2, offset2, len2, xOffset, xOffset2) }
    fn paintDX(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut charArray: Vec<char>, mut offset: i32, mut len: i32, mut charArray2: Vec<char>, mut offset2: i32, mut len2: i32, mut xOffset: i32) { BasicHud::paintDX(self.as_BasicHud_mut(), graphics, charArray, offset, len, charArray2, offset2, len2, xOffset) }
    fn paintOffsetAndLength(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut charArray: Vec<char>, mut offset: i32, mut len: i32) { BasicHud::paintOffsetAndLength(self.as_BasicHud_mut(), graphics, charArray, offset, len) }
    fn paintString(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut string: String) { BasicHud::paintString(self.as_BasicHud_mut(), graphics, string) }
}
impl BasicHudDyn for BasicHud {
    fn as_BasicHud(&self) -> &BasicHud { self }
    fn as_BasicHud_mut(&mut self) -> &mut BasicHud { self }
}


