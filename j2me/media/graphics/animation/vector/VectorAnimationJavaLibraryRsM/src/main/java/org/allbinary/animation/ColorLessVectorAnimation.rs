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
// package org.allbinary.animation
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::graphics::color::BasicColorFactory::BasicColorFactory;
use super::VectorAnimation::VectorAnimation;
use super::AnimationBehavior::AnimationBehavior;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ColorLessVectorAnimation {
    pub base: VectorAnimation,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ColorLessVectorAnimation
impl crate::java::lang::JavaCycles::JavaTrace for ColorLessVectorAnimation {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

impl crate::org::allbinary::animation::AnimationInterface::AnimationInterface for ColorLessVectorAnimation {
    fn nextFrame(&mut self) { crate::org::allbinary::animation::VectorAnimation::VectorAnimation::nextFrame(crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn::as_VectorAnimation_mut(self)) }
    fn paintThreedXYZ(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, p2: i32, p3: i32, p4: i32) { crate::org::allbinary::animation::Animation::Animation::paintThreedXYZ(crate::org::allbinary::animation::Animation::AnimationDyn::as_Animation_mut(self), p1, p2, p3, p4) }
}
impl crate::org::allbinary::animation::IndexedAnimationInterface::IndexedAnimationInterface for ColorLessVectorAnimation {
    fn reset(&mut self) { crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation::reset(crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::as_IndexedAnimation_mut(self)) }
    fn setFrame(&mut self, p1: i32) { crate::org::allbinary::animation::VectorAnimation::VectorAnimation::setFrame(crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn::as_VectorAnimation_mut(self), p1) }
    fn getFrame(&mut self) -> i32 { crate::org::allbinary::animation::VectorAnimation::VectorAnimation::getFrame(crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn::as_VectorAnimation_mut(self)) }
}
impl crate::org::allbinary::animation::SequenceInterface::SequenceInterface for ColorLessVectorAnimation {
    fn setSequence(&mut self, p1: Vec<i32>) { crate::org::allbinary::animation::VectorAnimation::VectorAnimation::setSequence(crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn::as_VectorAnimation_mut(self), p1) }
    fn getSequence(&mut self) -> Vec<i32> { crate::org::allbinary::animation::VectorAnimation::VectorAnimation::getSequence(crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn::as_VectorAnimation_mut(self)) }
}
impl crate::org::allbinary::animation::SequentialAnimationInterface::SequentialAnimationInterface for ColorLessVectorAnimation {
    fn getSize(&mut self) -> i32 { crate::org::allbinary::animation::VectorAnimation::VectorAnimation::getSize(crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn::as_VectorAnimation_mut(self)) }
    fn previousFrame(&mut self) { crate::org::allbinary::animation::VectorAnimation::VectorAnimation::previousFrame(crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn::as_VectorAnimation_mut(self)) }
}
impl crate::org::allbinary::animation::VectorAnimationInterface::VectorAnimationInterface for ColorLessVectorAnimation {
    fn getPoints(&mut self, p1: i32) -> Vec<Vec<i32>> { crate::org::allbinary::animation::VectorAnimation::VectorAnimation::getPoints(crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn::as_VectorAnimation_mut(self), p1) }
}
impl crate::org::allbinary::graphics::color::BasicColorCompositeSetterInterface::BasicColorCompositeSetterInterface for ColorLessVectorAnimation {
    fn setBasicColorP(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::graphics::color::BasicColor::BasicColor>>>) { crate::org::allbinary::animation::VectorAnimation::VectorAnimation::setBasicColorP(crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn::as_VectorAnimation_mut(self), p1) }
}
impl crate::org::allbinary::graphics::color::ColorCompositeInterface::ColorCompositeInterface for ColorLessVectorAnimation {
    fn getBasicColorP(&mut self) -> Option<Rc<RefCell<crate::org::allbinary::graphics::color::BasicColor::BasicColor>>> { crate::org::allbinary::animation::VectorAnimation::VectorAnimation::getBasicColorP(crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn::as_VectorAnimation_mut(self)) }
}
impl crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface for ColorLessVectorAnimation {
    fn paintXY(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) { Self::paintXY(self, graphics, x, y) }
}

impl ColorLessVectorAnimation {
    

    pub fn new_struct(mut currentPoints: Vec<Vec<Vec<i32>>>, mut animationBehavior: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehavior::AnimationBehaviorDyn>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(currentPoints, animationBehavior);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut currentPoints: Vec<Vec<Vec<i32>>>, mut animationBehavior: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehavior::AnimationBehaviorDyn>>>) {
        let this: &mut Self = self;
    this.base.init_struct(currentPoints.clone(), { let java_argument = ({ let java_field = jcall!(BasicColorFactory::getInstance()).WHITE.clone(); java_field }).clone(); java_argument }, animationBehavior.clone());
        // super(...) is in the struct literal above
    }

    pub fn new(mut currentPoints: Vec<Vec<Vec<i32>>>, mut animationBehavior: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehavior::AnimationBehaviorDyn>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(currentPoints, animationBehavior);
        this
    }
    

    pub fn paintXY(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) {
        self.paintVectors(graphics.clone(), x.clone(), y.clone());
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::AnimationInterface::AnimationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::AnimationInterface::AnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimationInterface::IndexedAnimationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimationInterface::IndexedAnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::SequenceInterface::SequenceInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::SequenceInterface::SequenceInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::SequentialAnimationInterface::SequentialAnimationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::SequentialAnimationInterface::SequentialAnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::VectorAnimationInterface::VectorAnimationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::VectorAnimationInterface::VectorAnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::color::BasicColorCompositeSetterInterface::BasicColorCompositeSetterInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::color::BasicColorCompositeSetterInterface::BasicColorCompositeSetterInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::color::ColorCompositeInterface::ColorCompositeInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::color::ColorCompositeInterface::ColorCompositeInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " ColorLessVectorAnimation VectorAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " ColorLessVectorAnimation VectorAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " ColorLessVectorAnimation VectorAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " ColorLessVectorAnimation VectorAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: VectorAnimation::default_struct(),
        }
    }
}
impl std::ops::Deref for ColorLessVectorAnimation {
    type Target = VectorAnimation;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ColorLessVectorAnimation {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::animation::Animation::AnimationDyn for ColorLessVectorAnimation {
    fn as_Animation(&self) -> &crate::org::allbinary::animation::Animation::Animation { &self.base.base.base }
    fn as_Animation_mut(&mut self) -> &mut crate::org::allbinary::animation::Animation::Animation { &mut self.base.base.base }
    fn setAlpha(&mut self, p1: i32) { crate::org::allbinary::animation::VectorAnimation::VectorAnimation::setAlpha(crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn::as_VectorAnimation_mut(self), p1) }
    fn nextFrame(&mut self) { crate::org::allbinary::animation::VectorAnimation::VectorAnimation::nextFrame(crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn::as_VectorAnimation_mut(self)) }
    fn paintXY(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) { Self::paintXY(self, graphics, x, y) }
    fn getBasicColorP(&mut self) -> Option<Rc<RefCell<crate::org::allbinary::graphics::color::BasicColor::BasicColor>>> { crate::org::allbinary::animation::VectorAnimation::VectorAnimation::getBasicColorP(crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn::as_VectorAnimation_mut(self)) }
    fn setBasicColorP(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::graphics::color::BasicColor::BasicColor>>>) { crate::org::allbinary::animation::VectorAnimation::VectorAnimation::setBasicColorP(crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn::as_VectorAnimation_mut(self), p1) }
    fn changeBasicColor(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::graphics::color::BasicColor::BasicColor>>>) { crate::org::allbinary::animation::VectorAnimation::VectorAnimation::changeBasicColor(crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn::as_VectorAnimation_mut(self), p1) }
    fn setScale(&mut self, p1: f32, p2: f32) { crate::org::allbinary::animation::VectorAnimation::VectorAnimation::setScale(crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn::as_VectorAnimation_mut(self), p1, p2) }
    fn setMaxScale(&mut self, p1: f32, p2: f32) { crate::org::allbinary::animation::VectorAnimation::VectorAnimation::setMaxScale(crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn::as_VectorAnimation_mut(self), p1, p2) }
}
impl crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn for ColorLessVectorAnimation {
    fn as_IndexedAnimation(&self) -> &crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation { &self.base.base }
    fn as_IndexedAnimation_mut(&mut self) -> &mut crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation { &mut self.base.base }
    fn setFrame(&mut self, p1: i32) { crate::org::allbinary::animation::VectorAnimation::VectorAnimation::setFrame(crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn::as_VectorAnimation_mut(self), p1) }
    fn getFrame(&mut self) -> i32 { crate::org::allbinary::animation::VectorAnimation::VectorAnimation::getFrame(crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn::as_VectorAnimation_mut(self)) }
    fn getAnimationSize(&mut self) -> i32 { crate::org::allbinary::animation::VectorAnimation::VectorAnimation::getAnimationSize(crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn::as_VectorAnimation_mut(self)) }
    fn getSize(&mut self) -> i32 { crate::org::allbinary::animation::VectorAnimation::VectorAnimation::getSize(crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn::as_VectorAnimation_mut(self)) }
    fn previousFrame(&mut self) { crate::org::allbinary::animation::VectorAnimation::VectorAnimation::previousFrame(crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn::as_VectorAnimation_mut(self)) }
    fn setSequence(&mut self, p1: Vec<i32>) { crate::org::allbinary::animation::VectorAnimation::VectorAnimation::setSequence(crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn::as_VectorAnimation_mut(self), p1) }
    fn getSequence(&mut self) -> Vec<i32> { crate::org::allbinary::animation::VectorAnimation::VectorAnimation::getSequence(crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn::as_VectorAnimation_mut(self)) }
}
impl crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn for ColorLessVectorAnimation {
    fn as_VectorAnimation(&self) -> &crate::org::allbinary::animation::VectorAnimation::VectorAnimation { &self.base }
    fn as_VectorAnimation_mut(&mut self) -> &mut crate::org::allbinary::animation::VectorAnimation::VectorAnimation { &mut self.base }
}
impl crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface for ColorLessVectorAnimation {
    fn set(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::khronos::opengles::GL::GL>>>) { crate::org::allbinary::animation::Animation::Animation::set(crate::org::allbinary::animation::Animation::AnimationDyn::as_Animation_mut(self), p1) }
}


