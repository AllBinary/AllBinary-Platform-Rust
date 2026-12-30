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
// package org.allbinary.animation.image
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::javax::microedition::lcdui::Image::Image;
use crate::org::allbinary::animation::AnimationBehavior::AnimationBehavior;
use crate::java::lang::Exception::*;
use super::ImageArrayAnimation::ImageArrayAnimation;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct AdjustedImageArrayAnimation {
    pub base: ImageArrayAnimation,
    pub dx: i32,
    pub dy: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of AdjustedImageArrayAnimation
impl crate::java::lang::JavaCycles::JavaTrace for AdjustedImageArrayAnimation {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

impl crate::org::allbinary::animation::AnimationInterface::AnimationInterface for AdjustedImageArrayAnimation {
    fn nextFrame(&mut self) { crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimation::nextFrame(crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimationDyn::as_ImageArrayAnimation_mut(self)) }
    fn paintThreedXYZ(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, p2: i32, p3: i32, p4: i32) { crate::org::allbinary::animation::Animation::Animation::paintThreedXYZ(crate::org::allbinary::animation::Animation::AnimationDyn::as_Animation_mut(self), p1, p2, p3, p4) }
}
impl crate::org::allbinary::animation::IndexedAnimationInterface::IndexedAnimationInterface for AdjustedImageArrayAnimation {
    fn reset(&mut self) { crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation::reset(crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::as_IndexedAnimation_mut(self)) }
    fn setFrame(&mut self, p1: i32) { crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimation::setFrame(crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimationDyn::as_ImageArrayAnimation_mut(self), p1) }
    fn getFrame(&mut self) -> i32 { crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimation::getFrame(crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimationDyn::as_ImageArrayAnimation_mut(self)) }
}
impl crate::org::allbinary::animation::SequenceInterface::SequenceInterface for AdjustedImageArrayAnimation {
    fn setSequence(&mut self, p1: Vec<i32>) { crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimation::setSequence(crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimationDyn::as_ImageArrayAnimation_mut(self), p1) }
    fn getSequence(&mut self) -> Vec<i32> { crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimation::getSequence(crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimationDyn::as_ImageArrayAnimation_mut(self)) }
}
impl crate::org::allbinary::animation::SequentialAnimationInterface::SequentialAnimationInterface for AdjustedImageArrayAnimation {
    fn getSize(&mut self) -> i32 { crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimation::getSize(crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimationDyn::as_ImageArrayAnimation_mut(self)) }
    fn previousFrame(&mut self) { crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimation::previousFrame(crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimationDyn::as_ImageArrayAnimation_mut(self)) }
}
impl crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface for AdjustedImageArrayAnimation {
    fn paintXY(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) { Self::paintXY(self, graphics, x, y) }
}

impl AdjustedImageArrayAnimation {
    

    pub fn new_struct(mut imageArray: Vec<Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>>, mut dx: i32, mut dy: i32, mut animationBehavior: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehavior::AnimationBehaviorDyn>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(imageArray, dx, dy, animationBehavior);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut imageArray: Vec<Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>>, mut dx: i32, mut dy: i32, mut animationBehavior: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehavior::AnimationBehaviorDyn>>>) {
        let this: &mut Self = self;
    this.base.init_struct(imageArray.clone(), animationBehavior.clone());
        // super(...) is in the struct literal above
        { let java_arguments = (dx.clone(), dy.clone(),); this.init(java_arguments.0, java_arguments.1) };
    }

    pub fn new(mut imageArray: Vec<Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>>, mut dx: i32, mut dy: i32, mut animationBehavior: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehavior::AnimationBehaviorDyn>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(imageArray, dx, dy, animationBehavior);
        this
    }
    

    // throws Exception
    pub fn init(&mut self, mut dx: i32, mut dy: i32) {
        self.setDx(dx.clone());
        self.setDy(dy.clone());
    }
    

    pub fn paintXY(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) {
        { let java_arguments = (graphics.clone(), x + self.dx, y + self.dy,); self.base.paintXY(java_arguments.0, java_arguments.1, java_arguments.2) };
    }
    

    pub fn setDx(&mut self, mut dx: i32) {
        self.dx = dx.clone();
    }
    

    pub fn getDx(&mut self) -> i32 {
        return self.dx.clone();
    }
    

    pub fn setDy(&mut self, mut dy: i32) {
        self.dy = dy.clone();
    }
    

    pub fn getDy(&mut self) -> i32 {
        return self.dy.clone();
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
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " AdjustedImageArrayAnimation ImageArrayAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " AdjustedImageArrayAnimation ImageArrayAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " AdjustedImageArrayAnimation ImageArrayAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " AdjustedImageArrayAnimation ImageArrayAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: ImageArrayAnimation::default_struct(),
            dx: 0,
            dy: 0,
        }
    }
}
impl std::ops::Deref for AdjustedImageArrayAnimation {
    type Target = ImageArrayAnimation;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for AdjustedImageArrayAnimation {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimationDyn for AdjustedImageArrayAnimation {
    fn as_ImageArrayAnimation(&self) -> &crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimation { &self.base }
    fn as_ImageArrayAnimation_mut(&mut self) -> &mut crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimation { &mut self.base }
}
impl crate::org::allbinary::animation::Animation::AnimationDyn for AdjustedImageArrayAnimation {
    fn as_Animation(&self) -> &crate::org::allbinary::animation::Animation::Animation { &self.base.base.base }
    fn as_Animation_mut(&mut self) -> &mut crate::org::allbinary::animation::Animation::Animation { &mut self.base.base.base }
    fn nextFrame(&mut self) { crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimation::nextFrame(crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimationDyn::as_ImageArrayAnimation_mut(self)) }
    fn paintXY(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) { Self::paintXY(self, graphics, x, y) }
    fn setDx(&mut self, mut dx: i32) { Self::setDx(self, dx) }
    fn getDx(&mut self) -> i32 { Self::getDx(self) }
    fn setDy(&mut self, mut dy: i32) { Self::setDy(self, dy) }
    fn getDy(&mut self) -> i32 { Self::getDy(self) }
}
impl crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn for AdjustedImageArrayAnimation {
    fn as_IndexedAnimation(&self) -> &crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation { &self.base.base }
    fn as_IndexedAnimation_mut(&mut self) -> &mut crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation { &mut self.base.base }
    fn setFrame(&mut self, p1: i32) { crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimation::setFrame(crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimationDyn::as_ImageArrayAnimation_mut(self), p1) }
    fn getFrame(&mut self) -> i32 { crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimation::getFrame(crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimationDyn::as_ImageArrayAnimation_mut(self)) }
    fn getAnimationSize(&mut self) -> i32 { crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimation::getAnimationSize(crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimationDyn::as_ImageArrayAnimation_mut(self)) }
    fn getSize(&mut self) -> i32 { crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimation::getSize(crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimationDyn::as_ImageArrayAnimation_mut(self)) }
    fn previousFrame(&mut self) { crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimation::previousFrame(crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimationDyn::as_ImageArrayAnimation_mut(self)) }
    fn setSequence(&mut self, p1: Vec<i32>) { crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimation::setSequence(crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimationDyn::as_ImageArrayAnimation_mut(self), p1) }
    fn getSequence(&mut self) -> Vec<i32> { crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimation::getSequence(crate::org::allbinary::animation::image::ImageArrayAnimation::ImageArrayAnimationDyn::as_ImageArrayAnimation_mut(self)) }
}
impl crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface for AdjustedImageArrayAnimation {
    fn set(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::khronos::opengles::GL::GL>>>) { crate::org::allbinary::animation::Animation::Animation::set(crate::org::allbinary::animation::Animation::AnimationDyn::as_Animation_mut(self), p1) }
}


