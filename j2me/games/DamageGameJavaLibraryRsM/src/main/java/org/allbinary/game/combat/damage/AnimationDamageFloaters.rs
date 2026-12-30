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
// package org.allbinary.game.combat.damage
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation;
use crate::org::allbinary::graphics::displayable::CanvasStrings::CanvasStrings;
use crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::util::CircularIndexUtil::CircularIndexUtil;
use crate::org::allbinary::view::ViewPosition::ViewPosition;
use crate::org::allbinary::view::ViewPositionBase::ViewPositionBase;
use crate::java::lang::Exception::*;
use super::DamageFloaters::DamageFloaters;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct AnimationDamageFloaters {
    pub base: DamageFloaters,
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>,
    pub animationInterfaceArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>>>,
    pub circularIndexUtil: Option<Rc<RefCell<CircularIndexUtil>>>,
    pub dx: i32,
    pub dy: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of AnimationDamageFloaters
impl crate::java::lang::JavaCycles::JavaTrace for AnimationDamageFloaters {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.layerInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.animationInterfaceArray, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.circularIndexUtil, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.layerInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.animationInterfaceArray);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.circularIndexUtil);
    }
}


impl AnimationDamageFloaters {
    

    pub fn new_struct(mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut animationInterfaceArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>>>, mut dx: i32, mut dy: i32) -> Self {
        let mut this = Self {
            base: DamageFloaters::new_struct(),
            logUtil: None,
            layerInterface: None,
            animationInterfaceArray: Vec::new(),
            circularIndexUtil: None,
            dx: 0,
            dy: 0,
        };
        this.logUtil = LogUtil::getInstance();
        this.animationInterfaceArray = animationInterfaceArray.clone();
        for index in (0..=(this.animationInterfaceArray.len() as i32) - 1).rev() {
            { let java_receiver = this.animationInterfaceArray[(index) as usize].clone(); let java_arguments = (jcall!(this.animationInterfaceArray[(index) as usize]).getSize() - 1,); jcall!(java_receiver).setFrame(java_arguments.0); };
        }
        this.layerInterface = layerInterface.clone();
        this.circularIndexUtil = { let java_value = (CircularIndexUtil::createInstance((this.animationInterfaceArray.len() as i32).clone())).clone(); java_value };
        this.dx = dx.clone();
        this.dy = dy.clone();
        this
    }

    pub fn new(mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut animationInterfaceArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>>>, mut dx: i32, mut dy: i32) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(layerInterface, animationInterfaceArray, dx, dy))))
    }
    

    pub fn add(&mut self, mut damage: i32) {
        let mut i: i32 = jcall!(self.circularIndexUtil).getIndex();
        jcall!(self.animationInterfaceArray[(i) as usize]).setFrame(0);
        jcall!(self.circularIndexUtil).next();
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut viewPosition: Option<Rc<RefCell<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>>> = jcall!(self.layerInterface).getViewPosition();
            let mut x: i32 = jcall!(viewPosition).getX();
            let mut y: i32 = jcall!(viewPosition).getY();
            for index in (0..(self.animationInterfaceArray.len() as i32)) {
                let mut animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>> = self.animationInterfaceArray[(index) as usize].clone();
                if jcall!(animationInterface).getFrame() < jcall!(animationInterface).getAnimationSize() - 1 {
                    let mut delta: i32 = jcall!(animationInterface).getFrame() * 20;
                    jcall!(animationInterface).paintXY(graphics.clone(), x + self.dx, y - delta + self.dy);
                    jcall!(animationInterface).nextFrame();
                }
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
            let mut canvasStrings: Option<Rc<RefCell<CanvasStrings>>> = CanvasStrings::getInstance();
            jcall!(self.logUtil).put(({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(canvasStrings).PAINT.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }
}
impl std::ops::Deref for AnimationDamageFloaters {
    type Target = DamageFloaters;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for AnimationDamageFloaters {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::combat::damage::DamageFloaters::DamageFloatersDyn for AnimationDamageFloaters {
    fn as_DamageFloaters(&self) -> &crate::org::allbinary::game::combat::damage::DamageFloaters::DamageFloaters { &self.base }
    fn as_DamageFloaters_mut(&mut self) -> &mut crate::org::allbinary::game::combat::damage::DamageFloaters::DamageFloaters { &mut self.base }
    fn add(&mut self, mut damage: i32) { Self::add(self, damage) }
}
impl crate::org::allbinary::graphics::paint::Paintable::PaintableDyn for AnimationDamageFloaters {
    fn as_Paintable(&self) -> &crate::org::allbinary::graphics::paint::Paintable::Paintable { &self.base.base }
    fn as_Paintable_mut(&mut self) -> &mut crate::org::allbinary::graphics::paint::Paintable::Paintable { &mut self.base.base }
}
impl crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface for AnimationDamageFloaters {
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
    fn paintThreed(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::org::allbinary::graphics::paint::Paintable::Paintable::paintThreed(crate::org::allbinary::graphics::paint::Paintable::PaintableDyn::as_Paintable_mut(self), p1) }
}


