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
// package org.allbinary.animation.vector
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::AndroidUtil::AndroidUtil;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use super::CircleAnimation::CircleAnimation;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct AdjustedCircleAnimation {
    pub base: CircleAnimation,
    pub xAdjustment: i32,
    pub yAdjustment: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of AdjustedCircleAnimation
impl crate::java::lang::JavaCycles::JavaTrace for AdjustedCircleAnimation {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

impl crate::org::allbinary::graphics::color::BasicColorCompositeSetterInterface::BasicColorCompositeSetterInterface for AdjustedCircleAnimation {
    fn setBasicColorP(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::graphics::color::BasicColor::BasicColor>>>) { crate::org::allbinary::animation::vector::CircleAnimation::CircleAnimation::setBasicColorP(crate::org::allbinary::animation::vector::CircleAnimation::CircleAnimationDyn::as_CircleAnimation_mut(self), p1) }
}
impl crate::org::allbinary::graphics::color::ColorCompositeInterface::ColorCompositeInterface for AdjustedCircleAnimation {
    fn getBasicColorP(&mut self) -> Option<Rc<RefCell<crate::org::allbinary::graphics::color::BasicColor::BasicColor>>> { crate::org::allbinary::animation::vector::CircleAnimation::CircleAnimation::getBasicColorP(crate::org::allbinary::animation::vector::CircleAnimation::CircleAnimationDyn::as_CircleAnimation_mut(self)) }
}
impl crate::org::allbinary::animation::AnimationInterface::AnimationInterface for AdjustedCircleAnimation {
    fn nextFrame(&mut self) { crate::org::allbinary::animation::vector::CircleAnimation::CircleAnimation::nextFrame(crate::org::allbinary::animation::vector::CircleAnimation::CircleAnimationDyn::as_CircleAnimation_mut(self)) }
    fn paintThreedXYZ(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, p2: i32, p3: i32, p4: i32) { crate::org::allbinary::animation::Animation::Animation::paintThreedXYZ(crate::org::allbinary::animation::Animation::AnimationDyn::as_Animation_mut(self), p1, p2, p3, p4) }
}
impl crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface for AdjustedCircleAnimation {
    fn paintXY(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) { Self::paintXY(self, graphics, x, y) }
}

impl AdjustedCircleAnimation {
    

    pub fn createAnimation(mut width: i32, mut height: i32, mut xAdjustment: i32, mut yAdjustment: i32, mut basicColor: Option<Rc<RefCell<BasicColor>>>) -> Option<Rc<RefCell<AdjustedCircleAnimation>>> {
        let mut adjustedCircleAnimation: Option<Rc<RefCell<AdjustedCircleAnimation>>> = AdjustedCircleAnimation::new(width.clone(), height.clone(), basicColor.clone());
        jcall!(adjustedCircleAnimation).initXY(xAdjustment.clone(), yAdjustment.clone());
        return adjustedCircleAnimation.clone();
    }
    

    pub fn createW(mut width: i32, mut height: i32, mut innerWidth: i32, mut basicColor: Option<Rc<RefCell<BasicColor>>>) -> Option<Rc<RefCell<AdjustedCircleAnimation>>> {
        let mut adjustedCircleAnimation: Option<Rc<RefCell<AdjustedCircleAnimation>>> = AdjustedCircleAnimation::new(width.clone(), height.clone(), basicColor.clone());
        jcall!(adjustedCircleAnimation).init(innerWidth.clone());
        return adjustedCircleAnimation.clone();
    }
    

    pub fn new_struct(mut width: i32, mut height: i32, mut basicColor: Option<Rc<RefCell<BasicColor>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(width, height, basicColor);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut width: i32, mut height: i32, mut basicColor: Option<Rc<RefCell<BasicColor>>>) {
        let this: &mut Self = self;
    this.base.init_struct(width.clone(), height.clone(), basicColor.clone());
        // super(...) is in the struct literal above
    }

    pub fn new(mut width: i32, mut height: i32, mut basicColor: Option<Rc<RefCell<BasicColor>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(width, height, basicColor);
        this
    }
    

    pub fn initXY(&mut self, mut xAdjustment: i32, mut yAdjustment: i32) {
        self.xAdjustment = xAdjustment.clone();
        self.yAdjustment = yAdjustment.clone();
    }
    

    pub fn init(&mut self, mut innerWidth: i32) {
        if AndroidUtil::isAndroid() {
            let mut widthPortion: i32 = (((innerWidth / 3) * 10) / 7);
            self.xAdjustment = -((self.width >> 1) - widthPortion);
            self.yAdjustment = self.xAdjustment.clone();
        } else {
            self.xAdjustment = -((self.width >> 1) - innerWidth);
            self.yAdjustment = self.xAdjustment.clone();
        }
    }
    

    pub fn paintXY(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) {
        { let java_receiver = self.basicSetColorUtil.clone(); let java_arguments = (graphics.clone(), { let java_argument = self.getBasicColorP(); java_argument }, { let java_argument = self.getColor(); java_argument },); jcall!(java_receiver).setBasicColorP3(java_arguments.0, java_arguments.1, java_arguments.2); };
        jcall!(graphics).drawArc(x + self.xAdjustment, y + self.yAdjustment, self.width.clone(), self.height.clone(), 0, self.TOTAL_ANGLE.clone());
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::color::BasicColorCompositeSetterInterface::BasicColorCompositeSetterInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::color::BasicColorCompositeSetterInterface::BasicColorCompositeSetterInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::color::ColorCompositeInterface::ColorCompositeInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::color::ColorCompositeInterface::ColorCompositeInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::AnimationInterface::AnimationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::AnimationInterface::AnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " AdjustedCircleAnimation CircleAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::vector::CircleAnimation::CircleAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::vector::CircleAnimation::CircleAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " AdjustedCircleAnimation CircleAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::vector::CircleAnimation::CircleAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::vector::CircleAnimation::CircleAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " AdjustedCircleAnimation CircleAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: CircleAnimation::default_struct(),
            xAdjustment: 0,
            yAdjustment: 0,
        }
    }
}
impl std::ops::Deref for AdjustedCircleAnimation {
    type Target = CircleAnimation;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for AdjustedCircleAnimation {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::animation::vector::CircleAnimation::CircleAnimationDyn for AdjustedCircleAnimation {
    fn as_CircleAnimation(&self) -> &crate::org::allbinary::animation::vector::CircleAnimation::CircleAnimation { &self.base }
    fn as_CircleAnimation_mut(&mut self) -> &mut crate::org::allbinary::animation::vector::CircleAnimation::CircleAnimation { &mut self.base }
}
impl crate::org::allbinary::animation::Animation::AnimationDyn for AdjustedCircleAnimation {
    fn as_Animation(&self) -> &crate::org::allbinary::animation::Animation::Animation { &self.base.base }
    fn as_Animation_mut(&mut self) -> &mut crate::org::allbinary::animation::Animation::Animation { &mut self.base.base }
    fn nextFrame(&mut self) { crate::org::allbinary::animation::vector::CircleAnimation::CircleAnimation::nextFrame(crate::org::allbinary::animation::vector::CircleAnimation::CircleAnimationDyn::as_CircleAnimation_mut(self)) }
    fn paintXY(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) { Self::paintXY(self, graphics, x, y) }
    fn getBasicColorP(&mut self) -> Option<Rc<RefCell<crate::org::allbinary::graphics::color::BasicColor::BasicColor>>> { crate::org::allbinary::animation::vector::CircleAnimation::CircleAnimation::getBasicColorP(crate::org::allbinary::animation::vector::CircleAnimation::CircleAnimationDyn::as_CircleAnimation_mut(self)) }
    fn setBasicColorP(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::graphics::color::BasicColor::BasicColor>>>) { crate::org::allbinary::animation::vector::CircleAnimation::CircleAnimation::setBasicColorP(crate::org::allbinary::animation::vector::CircleAnimation::CircleAnimationDyn::as_CircleAnimation_mut(self), p1) }
}
impl crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface for AdjustedCircleAnimation {
    fn set(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::khronos::opengles::GL::GL>>>) { crate::org::allbinary::animation::Animation::Animation::set(crate::org::allbinary::animation::Animation::AnimationDyn::as_Animation_mut(self), p1) }
}


