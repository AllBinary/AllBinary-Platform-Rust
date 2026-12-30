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
// package org.allbinary.game.ag.life
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::game::health::Health::Health;
use crate::org::allbinary::game::health::HealthBarAnimation::HealthBarAnimation;
use crate::org::allbinary::game::health::HealthBarTwodAnimation::HealthBarTwodAnimation;
use crate::org::allbinary::game::health::HealthInterface::HealthInterface;
use crate::org::allbinary::game::health::HealthListenerInterface::HealthListenerInterface;
use crate::org::allbinary::graphics::paint::Paintable::Paintable;
use crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer;
use crate::java::lang::Exception::*;
use super::Life::Life;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct HealthIncludingLifeBar {
    pub base: Paintable,
    pub animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::health::HealthBarAnimation::HealthBarAnimationDyn>>>,
    pub life: Option<Rc<RefCell<Life>>>,
    pub healthInterface: Option<Rc<RefCell<dyn HealthInterface>>>,
    pub allbinaryLayer: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of HealthIncludingLifeBar
impl crate::java::lang::JavaCycles::JavaTrace for HealthIncludingLifeBar {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.animationInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.life, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.healthInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.allbinaryLayer, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.animationInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.life);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.healthInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.allbinaryLayer);
    }
}

impl HealthListenerInterface for HealthIncludingLifeBar {
    fn onHealthChange(&mut self) { Self::onHealthChange(self) }
}

impl HealthIncludingLifeBar {
    

    // throws Exception
    pub fn createHealthIncludingLifeBar(mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut life: Option<Rc<RefCell<Life>>>, mut healthInterface: Option<Rc<RefCell<Health>>>, mut location: i32, mut direction: i32) -> Option<Rc<RefCell<HealthIncludingLifeBar>>> {
        return HealthIncludingLifeBar::new(layerInterface.clone(), life.clone(), healthInterface.clone(), HealthBarTwodAnimation::new(layerInterface.clone(), location.clone()).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::health::HealthBarAnimation::HealthBarAnimationDyn>>), direction.clone());
    }
    

    pub fn new_struct(mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut life: Option<Rc<RefCell<Life>>>, mut healthInterface: Option<Rc<RefCell<Health>>>, mut animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::health::HealthBarAnimation::HealthBarAnimationDyn>>>, mut direction: i32) -> Self {
        let mut this = Self {
            base: Paintable::new_struct(),
            animationInterface: None,
            life: None,
            healthInterface: None,
            allbinaryLayer: None,
        };
        this.allbinaryLayer = layerInterface.clone();
        this.animationInterface = animationInterface.clone();
        this.life = life.clone();
        this.healthInterface = healthInterface.clone().map(|reference| reference as Rc<RefCell<dyn HealthInterface>>);
        this
    }

    pub fn new(mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut life: Option<Rc<RefCell<Life>>>, mut healthInterface: Option<Rc<RefCell<Health>>>, mut animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::health::HealthBarAnimation::HealthBarAnimationDyn>>>, mut direction: i32) -> Option<Rc<RefCell<Self>>> {
        let this = Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(layerInterface.clone(), life.clone(), healthInterface.clone(), animationInterface.clone(), direction.clone()))));
            jcall!(jcall!(this).healthInterface).addListener(this.clone().map(|reference| reference as Rc<RefCell<dyn HealthListenerInterface>>));
            jcall!(this).onHealthChange();
        this
    }
    

    pub fn onHealthChange(&mut self) {
        { let java_receiver = self.animationInterface.clone(); let java_arguments = (((jcall!(self.healthInterface).getHealth() + (jcall!(self.healthInterface).getMaxHealth() * ((jcall!(self.life).get()) as i32))) * jcall!(self.allbinaryLayer).getWidth()) / (jcall!(self.healthInterface).getMaxHealth() + (jcall!(self.healthInterface).getMaxHealth() * ((jcall!(self.life).getStartLives()) as i32))),); jcall!(java_receiver).onHealthChange(java_arguments.0); };
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        jcall!(self.animationInterface).paintXY(graphics.clone(), 0, 0);
    }
    

    pub fn paintThreed(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        jcall!(self.animationInterface).paintThreedXYZ(graphics.clone(), 0, 0, 0);
    }
}
impl std::ops::Deref for HealthIncludingLifeBar {
    type Target = Paintable;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for HealthIncludingLifeBar {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::graphics::paint::Paintable::PaintableDyn for HealthIncludingLifeBar {
    fn as_Paintable(&self) -> &crate::org::allbinary::graphics::paint::Paintable::Paintable { &self.base }
    fn as_Paintable_mut(&mut self) -> &mut crate::org::allbinary::graphics::paint::Paintable::Paintable { &mut self.base }
}
impl crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface for HealthIncludingLifeBar {
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
    fn paintThreed(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paintThreed(self, graphics) }
}


