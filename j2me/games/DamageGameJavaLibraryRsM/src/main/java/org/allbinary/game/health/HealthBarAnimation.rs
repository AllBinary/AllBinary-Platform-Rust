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
// package org.allbinary.game.health
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::animation::Animation::Animation;
use crate::org::allbinary::game::graphics::hud::BasicHudFactory::BasicHudFactory;
use crate::org::allbinary::graphics::color::BasicColorFactory::BasicColorFactory;
use crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct HealthBarAnimation {
    pub base: Animation,
    pub basicColorFactory: Option<Rc<RefCell<BasicColorFactory>>>,
    pub x2: i32,
    pub thickness: i32,
    pub location: i32,
    pub allbinaryLayer: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of HealthBarAnimation
impl crate::java::lang::JavaCycles::JavaTrace for HealthBarAnimation {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.basicColorFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.allbinaryLayer, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.basicColorFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.allbinaryLayer);
    }
}

impl crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface for HealthBarAnimation {
    fn paintXY(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, p2: i32, p3: i32) { crate::org::allbinary::animation::Animation::Animation::paintXY(crate::org::allbinary::animation::Animation::AnimationDyn::as_Animation_mut(self), p1, p2, p3) }
}
impl crate::org::allbinary::animation::AnimationInterface::AnimationInterface for HealthBarAnimation {
    fn nextFrame(&mut self) { crate::org::allbinary::animation::Animation::Animation::nextFrame(crate::org::allbinary::animation::Animation::AnimationDyn::as_Animation_mut(self)) }
    fn paintThreedXYZ(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, p2: i32, p3: i32, p4: i32) { crate::org::allbinary::animation::Animation::Animation::paintThreedXYZ(crate::org::allbinary::animation::Animation::AnimationDyn::as_Animation_mut(self), p1, p2, p3, p4) }
}

impl HealthBarAnimation {
    

    pub fn new_struct(mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut location: i32) -> Self {
        let mut this = Self {
            base: Animation::new_struct(),
            basicColorFactory: None,
            x2: 0,
            thickness: 0,
            location: 0,
            allbinaryLayer: None,
        };
        this.basicColorFactory = BasicColorFactory::getInstance();
        this.allbinaryLayer = layerInterface.clone();
        this.location = location.clone();
        let mut basicHudFactory: Option<Rc<RefCell<BasicHudFactory>>> = BasicHudFactory::getInstance();
        if this.location != ({ let java_field = jcall!(basicHudFactory).TOPLEFT.clone(); java_field }) && this.location != ({ let java_field = jcall!(basicHudFactory).BOTTOMLEFT.clone(); java_field }) {
            panic!("{:?}", format!("{}: {:?}", "Exception", (String::from("Location Not Valid"))));
        }
        if jcall!(layerInterface).getWidth() > 40 {
            this.thickness = 3;
        } else if jcall!(layerInterface).getWidth() > 20 {
            this.thickness = 2;
        } else {
            this.thickness = 1;
        }
        this
    }

    pub fn new(mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut location: i32) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(layerInterface, location)))))
    }
    

    pub fn onHealthChange(&mut self, mut newX2: i32) {
        self.x2 = newX2.clone();
        let mut quarter: i32 = (crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::paint_coordinate(&self.allbinaryLayer, 3).unwrap_or_else(|| jcall!(self.allbinaryLayer).getWidth()) >> 2);
        if self.x2 > quarter * 3 {
            self.basicColor = { let java_value = (({ let java_field = jcall!(self.basicColorFactory).GREEN.clone(); java_field })).clone(); java_value }.clone();
            self.colorP = { let java_value = (jcall!(self.basicColor).intValue()).clone(); java_value };
        } else if self.x2 > quarter * 2 {
            self.basicColor = { let java_value = (({ let java_field = jcall!(self.basicColorFactory).YELLOW.clone(); java_field })).clone(); java_value }.clone();
            self.colorP = { let java_value = (jcall!(self.basicColor).intValue()).clone(); java_value };
        } else if self.x2 > quarter {
            self.basicColor = { let java_value = (({ let java_field = jcall!(self.basicColorFactory).ORANGE.clone(); java_field })).clone(); java_value }.clone();
            self.colorP = { let java_value = (jcall!(self.basicColor).intValue()).clone(); java_value };
        } else {
            self.basicColor = { let java_value = (({ let java_field = jcall!(self.basicColorFactory).RED.clone(); java_field })).clone(); java_value }.clone();
            self.colorP = { let java_value = (jcall!(self.basicColor).intValue()).clone(); java_value };
        }
    }
    

    pub fn getY(&mut self) -> i32 {
        let mut basicHudFactory: Option<Rc<RefCell<BasicHudFactory>>> = BasicHudFactory::getInstance();
        if self.location == ({ let java_field = jcall!(basicHudFactory).TOPLEFT.clone(); java_field }) {
            return jcall!(crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::part_view((self.allbinaryLayer).clone())).getY() - 4;
        } else if self.location == ({ let java_field = jcall!(basicHudFactory).BOTTOMLEFT.clone(); java_field }) {
            return jcall!(crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::part_view((self.allbinaryLayer).clone())).getY2() + 4;
        }
        return -1;
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::AnimationInterface::AnimationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::AnimationInterface::AnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " HealthBarAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::health::HealthBarAnimation::HealthBarAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::health::HealthBarAnimation::HealthBarAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " HealthBarAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: Animation::default_struct(),
            basicColorFactory: None,
            x2: 0,
            thickness: 0,
            location: 0,
            allbinaryLayer: None,
        }
    }
}
impl std::ops::Deref for HealthBarAnimation {
    type Target = Animation;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for HealthBarAnimation {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait HealthBarAnimationDyn: crate::org::allbinary::animation::Animation::AnimationDyn {
    fn as_HealthBarAnimation(&self) -> &HealthBarAnimation;
    fn as_HealthBarAnimation_mut(&mut self) -> &mut HealthBarAnimation;
    fn onHealthChange(&mut self, mut newX2: i32) { HealthBarAnimation::onHealthChange(self.as_HealthBarAnimation_mut(), newX2) }
    fn getY(&mut self) -> i32 { HealthBarAnimation::getY(self.as_HealthBarAnimation_mut()) }
}
impl HealthBarAnimationDyn for HealthBarAnimation {
    fn as_HealthBarAnimation(&self) -> &HealthBarAnimation { self }
    fn as_HealthBarAnimation_mut(&mut self) -> &mut HealthBarAnimation { self }
}

impl crate::org::allbinary::animation::Animation::AnimationDyn for HealthBarAnimation {
    fn as_Animation(&self) -> &crate::org::allbinary::animation::Animation::Animation { &self.base }
    fn as_Animation_mut(&mut self) -> &mut crate::org::allbinary::animation::Animation::Animation { &mut self.base }
}
impl crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface for HealthBarAnimation {
    fn set(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::khronos::opengles::GL::GL>>>) { crate::org::allbinary::animation::Animation::Animation::set(crate::org::allbinary::animation::Animation::AnimationDyn::as_Animation_mut(self), p1) }
}


