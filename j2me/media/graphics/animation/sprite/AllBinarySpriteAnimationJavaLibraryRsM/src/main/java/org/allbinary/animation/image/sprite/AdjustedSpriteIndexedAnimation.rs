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
// package org.allbinary.animation.image.sprite
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::javax::microedition::lcdui::Image::Image;
use crate::javax::microedition::lcdui::game::Sprite::Sprite;
use crate::org::allbinary::animation::AnimationBehavior::AnimationBehavior;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use crate::org::allbinary::graphics::color::BasicColorUtil::BasicColorUtil;
use crate::java::lang::Exception::*;
use super::SpriteIndexedAnimation::SpriteIndexedAnimation;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct AdjustedSpriteIndexedAnimation {
    pub base: SpriteIndexedAnimation,
    pub dx: i32,
    pub dy: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of AdjustedSpriteIndexedAnimation
impl crate::java::lang::JavaCycles::JavaTrace for AdjustedSpriteIndexedAnimation {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

impl crate::org::allbinary::animation::AnimationInterface::AnimationInterface for AdjustedSpriteIndexedAnimation {
    fn nextFrame(&mut self) { crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimation::nextFrame(crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn::as_SpriteIndexedAnimation_mut(self)) }
    fn paintThreedXYZ(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, p2: i32, p3: i32, p4: i32) { crate::org::allbinary::animation::Animation::Animation::paintThreedXYZ(crate::org::allbinary::animation::Animation::AnimationDyn::as_Animation_mut(self), p1, p2, p3, p4) }
}
impl crate::org::allbinary::animation::IndexedAnimationInterface::IndexedAnimationInterface for AdjustedSpriteIndexedAnimation {
    fn reset(&mut self) { crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation::reset(crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::as_IndexedAnimation_mut(self)) }
    fn setFrame(&mut self, p1: i32) { crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimation::setFrame(crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn::as_SpriteIndexedAnimation_mut(self), p1) }
    fn getFrame(&mut self) -> i32 { crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimation::getFrame(crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn::as_SpriteIndexedAnimation_mut(self)) }
}
impl crate::org::allbinary::animation::SequenceInterface::SequenceInterface for AdjustedSpriteIndexedAnimation {
    fn setSequence(&mut self, p1: Vec<i32>) { crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimation::setSequence(crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn::as_SpriteIndexedAnimation_mut(self), p1) }
    fn getSequence(&mut self) -> Vec<i32> { crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimation::getSequence(crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn::as_SpriteIndexedAnimation_mut(self)) }
}
impl crate::org::allbinary::animation::SequentialAnimationInterface::SequentialAnimationInterface for AdjustedSpriteIndexedAnimation {
    fn getSize(&mut self) -> i32 { crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimation::getSize(crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn::as_SpriteIndexedAnimation_mut(self)) }
    fn previousFrame(&mut self) { crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimation::previousFrame(crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn::as_SpriteIndexedAnimation_mut(self)) }
}
impl crate::org::allbinary::graphics::color::BasicColorCompositeSetterInterface::BasicColorCompositeSetterInterface for AdjustedSpriteIndexedAnimation {
    fn setBasicColorP(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::graphics::color::BasicColor::BasicColor>>>) { crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimation::setBasicColorP(crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn::as_SpriteIndexedAnimation_mut(self), p1) }
}
impl crate::org::allbinary::graphics::color::ColorCompositeInterface::ColorCompositeInterface for AdjustedSpriteIndexedAnimation {
    fn getBasicColorP(&mut self) -> Option<Rc<RefCell<crate::org::allbinary::graphics::color::BasicColor::BasicColor>>> { crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimation::getBasicColorP(crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn::as_SpriteIndexedAnimation_mut(self)) }
}
impl crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface for AdjustedSpriteIndexedAnimation {
    fn paintXY(&mut self, mut g: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) { Self::paintXY(self, g, x, y) }
}

impl AdjustedSpriteIndexedAnimation {
    

    pub fn new_struct(mut sprite: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::game::Sprite::SpriteDyn>>>, mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut basicColorArray: Vec<Option<Rc<RefCell<BasicColor>>>>, mut dx: i32, mut dy: i32, mut animationBehavior: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehavior::AnimationBehaviorDyn>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(sprite, image, basicColorArray, dx, dy, animationBehavior);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut sprite: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::game::Sprite::SpriteDyn>>>, mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut basicColorArray: Vec<Option<Rc<RefCell<BasicColor>>>>, mut dx: i32, mut dy: i32, mut animationBehavior: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehavior::AnimationBehaviorDyn>>>) {
        let this: &mut Self = self;
    this.base.init_struct(sprite.clone(), image.clone(), basicColorArray.clone(), animationBehavior.clone());
        // super(...) is in the struct literal above
        this.dx = dx.clone();
        this.dy = dy.clone();
    }

    pub fn new(mut sprite: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::game::Sprite::SpriteDyn>>>, mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut basicColorArray: Vec<Option<Rc<RefCell<BasicColor>>>>, mut dx: i32, mut dy: i32, mut animationBehavior: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehavior::AnimationBehaviorDyn>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(sprite, image, basicColorArray, dx, dy, animationBehavior);
        this
    }
    

    pub fn paintFrame(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut frame: i32, mut x: i32, mut y: i32) {
        self.setFrame(frame.clone());
        jcall!(self.sprite).setPosition(x + self.dx, y + self.dy);
        { let java_arguments = (graphics.clone(),); self.base.paint(java_arguments.0) };
    }
    

    pub fn paintXY(&mut self, mut g: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) {
        jcall!(self.sprite).setPosition(x + self.dx, y + self.dy);
        { let java_arguments = (g.clone(),); self.base.paint(java_arguments.0) };
    }
    

    pub fn paint(&mut self, mut g: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        jcall!(self.sprite).setPosition(self.dx.clone(), self.dy.clone());
        { let java_arguments = (g.clone(),); self.base.paint(java_arguments.0) };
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
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::color::BasicColorCompositeSetterInterface::BasicColorCompositeSetterInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::color::BasicColorCompositeSetterInterface::BasicColorCompositeSetterInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::color::ColorCompositeInterface::ColorCompositeInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::color::ColorCompositeInterface::ColorCompositeInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " AdjustedSpriteIndexedAnimation SpriteIndexedAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " AdjustedSpriteIndexedAnimation SpriteIndexedAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " AdjustedSpriteIndexedAnimation SpriteIndexedAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " AdjustedSpriteIndexedAnimation SpriteIndexedAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: SpriteIndexedAnimation::default_struct(),
            dx: 0,
            dy: 0,
        }
    }
}
impl std::ops::Deref for AdjustedSpriteIndexedAnimation {
    type Target = SpriteIndexedAnimation;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for AdjustedSpriteIndexedAnimation {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn for AdjustedSpriteIndexedAnimation {
    fn as_SpriteIndexedAnimation(&self) -> &crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimation { &self.base }
    fn as_SpriteIndexedAnimation_mut(&mut self) -> &mut crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimation { &mut self.base }
    fn paintFrame(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut frame: i32, mut x: i32, mut y: i32) { Self::paintFrame(self, graphics, frame, x, y) }
    fn paint(&mut self, mut g: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, g) }
}
impl crate::org::allbinary::animation::Animation::AnimationDyn for AdjustedSpriteIndexedAnimation {
    fn as_Animation(&self) -> &crate::org::allbinary::animation::Animation::Animation { &self.base.base.base }
    fn as_Animation_mut(&mut self) -> &mut crate::org::allbinary::animation::Animation::Animation { &mut self.base.base.base }
    fn nextFrame(&mut self) { crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimation::nextFrame(crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn::as_SpriteIndexedAnimation_mut(self)) }
    fn paintXY(&mut self, mut g: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) { Self::paintXY(self, g, x, y) }
    fn getBasicColorP(&mut self) -> Option<Rc<RefCell<crate::org::allbinary::graphics::color::BasicColor::BasicColor>>> { crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimation::getBasicColorP(crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn::as_SpriteIndexedAnimation_mut(self)) }
    fn setBasicColorP(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::graphics::color::BasicColor::BasicColor>>>) { crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimation::setBasicColorP(crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn::as_SpriteIndexedAnimation_mut(self), p1) }
}
impl crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn for AdjustedSpriteIndexedAnimation {
    fn as_IndexedAnimation(&self) -> &crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation { &self.base.base }
    fn as_IndexedAnimation_mut(&mut self) -> &mut crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation { &mut self.base.base }
    fn setFrame(&mut self, p1: i32) { crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimation::setFrame(crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn::as_SpriteIndexedAnimation_mut(self), p1) }
    fn getFrame(&mut self) -> i32 { crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimation::getFrame(crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn::as_SpriteIndexedAnimation_mut(self)) }
    fn getAnimationSize(&mut self) -> i32 { crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimation::getAnimationSize(crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn::as_SpriteIndexedAnimation_mut(self)) }
    fn getSize(&mut self) -> i32 { crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimation::getSize(crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn::as_SpriteIndexedAnimation_mut(self)) }
    fn previousFrame(&mut self) { crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimation::previousFrame(crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn::as_SpriteIndexedAnimation_mut(self)) }
    fn isLastFrame(&mut self) -> bool { crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimation::isLastFrame(crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn::as_SpriteIndexedAnimation_mut(self)) }
    fn setSequence(&mut self, p1: Vec<i32>) { crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimation::setSequence(crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn::as_SpriteIndexedAnimation_mut(self), p1) }
    fn getSequence(&mut self) -> Vec<i32> { crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimation::getSequence(crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn::as_SpriteIndexedAnimation_mut(self)) }
}
impl crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface for AdjustedSpriteIndexedAnimation {
    fn set(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::khronos::opengles::GL::GL>>>) { crate::org::allbinary::animation::Animation::Animation::set(crate::org::allbinary::animation::Animation::AnimationDyn::as_Animation_mut(self), p1) }
}


