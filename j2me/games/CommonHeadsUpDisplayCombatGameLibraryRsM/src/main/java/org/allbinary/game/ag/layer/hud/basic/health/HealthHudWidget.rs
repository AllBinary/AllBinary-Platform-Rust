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
// package org.allbinary.game.ag.layer.hud.basic.health
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::animation::Animation::Animation;
use crate::org::allbinary::game::graphics::hud::BasicHud::BasicHud;
use crate::org::allbinary::game::health::Health::Health;
use crate::org::allbinary::game::health::HealthListenerInterface::HealthListenerInterface;
use crate::org::allbinary::graphics::color::BasicColorFactory::BasicColorFactory;
use crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface;
use crate::org::allbinary::time::GameTickTimeDelayHelper::GameTickTimeDelayHelper;
use crate::org::allbinary::time::GameTickTimeDelayHelperFactory::GameTickTimeDelayHelperFactory;
use crate::org::allbinary::time::NoTimeDelayHelper::NoTimeDelayHelper;
use crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelper;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct HealthHudWidget {
    pub base: BasicHud,
    pub healthScale: i32,
    pub animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>,
    pub healthInterface: Option<Rc<RefCell<Health>>>,
    pub max: i32,
    pub xArray: Vec<i32>,
    pub gameTickTimeDelayHelper: Option<Rc<RefCell<GameTickTimeDelayHelper>>>,
    pub timeDelayHelper: Option<Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>>,
    pub slowBeatTimeDelayHelper: Option<Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>>,
    pub mediumBeatTimeDelayHelper: Option<Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>>,
    pub fastBeatTimeDelayHelper: Option<Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of HealthHudWidget
impl crate::java::lang::JavaCycles::JavaTrace for HealthHudWidget {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.animationInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.healthInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameTickTimeDelayHelper, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.timeDelayHelper, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.slowBeatTimeDelayHelper, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.mediumBeatTimeDelayHelper, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.fastBeatTimeDelayHelper, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.animationInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.healthInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameTickTimeDelayHelper);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.timeDelayHelper);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.slowBeatTimeDelayHelper);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.mediumBeatTimeDelayHelper);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.fastBeatTimeDelayHelper);
    }
}

impl PaintableInterface for HealthHudWidget {
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
    fn paintThreed(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paintThreed(self, graphics) }
}
impl HealthListenerInterface for HealthHudWidget {
    fn onHealthChange(&mut self) { Self::onHealthChange(self) }
}

impl HealthHudWidget {
    

    pub fn new_struct(mut animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>, mut healthInterface: Option<Rc<RefCell<Health>>>, mut location: i32, mut direction: i32) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(animationInterface, healthInterface, location, direction);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>, mut healthInterface: Option<Rc<RefCell<Health>>>, mut location: i32, mut direction: i32) {
        let this: &mut Self = self;
    this.base.init_struct(location.clone(), direction.clone(), 2, { let java_argument = ({ let java_field = jcall!(BasicColorFactory::getInstance()).WHITE.clone(); java_field }).clone(); java_argument });
        this.gameTickTimeDelayHelper = GameTickTimeDelayHelperFactory::getInstance();
        this.timeDelayHelper = crate::org::allbinary::time::NoTimeDelayHelper::NoTimeDelayHelper_SINGLETON.with(Clone::clone).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>);
        this.slowBeatTimeDelayHelper = TimeDelayHelper::new(1280).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>);
        this.mediumBeatTimeDelayHelper = TimeDelayHelper::new(640).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>);
        this.fastBeatTimeDelayHelper = TimeDelayHelper::new(320).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>);
        // super(...) is in the struct literal above
        this.animationInterface = animationInterface.clone();
        this.healthInterface = healthInterface.clone();
        jcall!(this.healthInterface).addListener(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::health::HealthListenerInterface::HealthListenerInterface>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*this))));
        this.healthScale = { let java_value = ((jcall!(this.healthInterface).getMaxHealth() / 6) + 1).clone(); java_value };
        this.onHealthChange();
        this.updateMaxWidth = { let java_value = (jcall!(healthInterface).getMaxHealth() * 16).clone(); java_value };
        this.updateMaxHeight = 16;
        this.xArray = vec![0; (30) as usize];
        this.update();
    }

    pub fn new(mut animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>, mut healthInterface: Option<Rc<RefCell<Health>>>, mut location: i32, mut direction: i32) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(animationInterface, healthInterface, location, direction);
        this
    }
    

    pub fn update(&mut self) {
        if !self.xArray.is_empty() {
            for index in (0..(self.xArray.len() as i32)) {
                { let java_index = (index) as usize; self.xArray[java_index] = self.getX() + (index * 16); };
            }
        }
    }
    

    pub fn setX(&mut self, mut x: i32) {
        { let java_arguments = (x.clone(),); self.base.setX(java_arguments.0) };
        self.update();
    }
    

    pub fn onHealthChange(&mut self) {
        self.max = { let java_value = ((jcall!(self.healthInterface).getHealth() / self.healthScale)).clone(); java_value };
        self.timeDelayHelper = { let java_value = (crate::org::allbinary::time::NoTimeDelayHelper::NoTimeDelayHelper_SINGLETON.with(Clone::clone)).clone(); java_value }.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>);
        if self.max <= 1 && jcall!(self.healthInterface).isAlive() {
            self.max = 1;
            if self.healthScale - jcall!(self.healthInterface).getHealth() > (self.healthScale * 2) / 3 {
                self.timeDelayHelper = self.slowBeatTimeDelayHelper.clone();
            } else if self.healthScale - jcall!(self.healthInterface).getHealth() > self.healthScale / 3 {
                self.timeDelayHelper = self.mediumBeatTimeDelayHelper.clone();
            } else {
                self.timeDelayHelper = self.fastBeatTimeDelayHelper.clone();
            }
        }
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        { if self.myFontProcessor.as_ref().is_some_and(|current| { let processor = current.borrow(); let any: &dyn std::any::Any = &*processor; any.downcast_ref::<crate::org::allbinary::graphics::font::UpdateMyFontProcessor::UpdateMyFontProcessor>().and_then(|p| p.updateMeasurementProcessor.as_ref()).is_some_and(|target| crate::java::lang::JavaSelf::java_self_object_address(target.as_ptr() as *const () as usize) == crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*self))) }) { self.updateMeasurement(graphics.clone()); } else { jcall!(self.myFontProcessor).process(graphics.clone()); } };
        for index in (0..self.max) {
            if jcall!(self.timeDelayHelper).isTime(({ let java_field = jcall!(self.gameTickTimeDelayHelper).startTime.clone(); java_field }).clone()) {
                { let java_receiver = self.animationInterface.clone(); let java_arguments = (graphics.clone(), self.xArray[(index) as usize].clone(), { let java_argument = self.getY(); java_argument },); jcall!(java_receiver).paintXY(java_arguments.0, java_arguments.1, java_arguments.2); };
            }
        }
    }
    

    pub fn paintThreed(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn PaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn PaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn HealthListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn HealthListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " HealthHudWidget BasicHud ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " HealthHudWidget BasicHud ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: BasicHud::default_struct(),
            healthScale: 0,
            animationInterface: None,
            healthInterface: None,
            max: 0,
            xArray: Vec::new(),
            gameTickTimeDelayHelper: None,
            timeDelayHelper: None,
            slowBeatTimeDelayHelper: None,
            mediumBeatTimeDelayHelper: None,
            fastBeatTimeDelayHelper: None,
        }
    }
}
impl std::ops::Deref for HealthHudWidget {
    type Target = BasicHud;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for HealthHudWidget {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn for HealthHudWidget {
    fn as_BasicHud(&self) -> &crate::org::allbinary::game::graphics::hud::BasicHud::BasicHud { &self.base }
    fn as_BasicHud_mut(&mut self) -> &mut crate::org::allbinary::game::graphics::hud::BasicHud::BasicHud { &mut self.base }
    fn setX(&mut self, mut x: i32) { Self::setX(self, x) }
}
impl crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface for HealthHudWidget {
    fn updateMeasurement(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::org::allbinary::game::graphics::hud::BasicHud::BasicHud::updateMeasurement(crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn::as_BasicHud_mut(self), p1) }
}


