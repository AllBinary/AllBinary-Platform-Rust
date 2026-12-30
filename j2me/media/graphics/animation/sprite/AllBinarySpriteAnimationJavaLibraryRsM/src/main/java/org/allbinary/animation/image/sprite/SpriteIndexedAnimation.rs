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
use crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use crate::org::allbinary::graphics::color::BasicColorFactory::BasicColorFactory;
use crate::org::allbinary::graphics::color::ColorCompositeInterface::ColorCompositeInterface;
use crate::org::allbinary::logic::math::PrimitiveIntUtil::PrimitiveIntUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::string::CommonLabels::CommonLabels;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct SpriteIndexedAnimation {
    pub base: IndexedAnimation,
    pub sprite: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::game::Sprite::SpriteDyn>>>,
    pub image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>,
    pub basicColorArray: Vec<Option<Rc<RefCell<BasicColor>>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of SpriteIndexedAnimation
impl crate::java::lang::JavaCycles::JavaTrace for SpriteIndexedAnimation {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.sprite, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.image, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.basicColorArray, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.sprite);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.image);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.basicColorArray);
    }
}

impl ColorCompositeInterface for SpriteIndexedAnimation {
    fn getBasicColorP(&mut self) -> Option<Rc<RefCell<BasicColor>>> { Self::getBasicColorP(self) }
}
impl crate::org::allbinary::graphics::color::BasicColorCompositeSetterInterface::BasicColorCompositeSetterInterface for SpriteIndexedAnimation {
    fn setBasicColorP(&mut self, mut basicColor: Option<Rc<RefCell<BasicColor>>>) { Self::setBasicColorP(self, basicColor) }
}
impl crate::org::allbinary::animation::AnimationInterface::AnimationInterface for SpriteIndexedAnimation {
    fn nextFrame(&mut self) { Self::nextFrame(self) }
    fn paintThreedXYZ(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, p2: i32, p3: i32, p4: i32) { crate::org::allbinary::animation::Animation::Animation::paintThreedXYZ(crate::org::allbinary::animation::Animation::AnimationDyn::as_Animation_mut(self), p1, p2, p3, p4) }
}
impl crate::org::allbinary::animation::IndexedAnimationInterface::IndexedAnimationInterface for SpriteIndexedAnimation {
    fn reset(&mut self) { crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation::reset(crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::as_IndexedAnimation_mut(self)) }
    fn setFrame(&mut self, mut frame: i32) { Self::setFrame(self, frame) }
    fn getFrame(&mut self) -> i32 { Self::getFrame(self) }
}
impl crate::org::allbinary::animation::SequenceInterface::SequenceInterface for SpriteIndexedAnimation {
    fn setSequence(&mut self, mut sequence: Vec<i32>) { Self::setSequence(self, sequence) }
    fn getSequence(&mut self) -> Vec<i32> { Self::getSequence(self) }
}
impl crate::org::allbinary::animation::SequentialAnimationInterface::SequentialAnimationInterface for SpriteIndexedAnimation {
    fn getSize(&mut self) -> i32 { Self::getSize(self) }
    fn previousFrame(&mut self) { Self::previousFrame(self) }
}
impl crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface for SpriteIndexedAnimation {
    fn paintXY(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) { Self::paintXY(self, graphics, x, y) }
}

impl SpriteIndexedAnimation {
    

    pub fn new_struct(mut sprite: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::game::Sprite::SpriteDyn>>>, mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut basicColorArray: Vec<Option<Rc<RefCell<BasicColor>>>>, mut animationBehavior: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehavior::AnimationBehaviorDyn>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(sprite, image, basicColorArray, animationBehavior);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut sprite: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::game::Sprite::SpriteDyn>>>, mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut basicColorArray: Vec<Option<Rc<RefCell<BasicColor>>>>, mut animationBehavior: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehavior::AnimationBehaviorDyn>>>) {
        let this: &mut Self = self;
    this.base = IndexedAnimation::new_struct(animationBehavior.clone());
        // super(...) is in the struct literal above
        this.sprite = sprite.clone();
        this.image = image.clone();
        this.basicColorArray = basicColorArray.clone();
        if (this.basicColorArray.len() as i32) != 0 && { let java_arguments = (); crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::getSize(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this)) } != (this.basicColorArray.len() as i32) {
            panic!("{:?}", format!("{}: {:?}", "Exception", ({ let java_argument = jcall!(StringMaker::new()).append(({ let java_field = jcall!(CommonLabels::getInstance()).TOTAL_LABEL.clone(); java_field }).clone()).appendint({ let java_argument = { let java_arguments = (); crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::getSize(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this)) }; java_argument }).append(String::from("!=")).appendint((this.basicColorArray.len() as i32).clone()).toString(); java_argument })));
        }
    }

    pub fn new(mut sprite: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::game::Sprite::SpriteDyn>>>, mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut basicColorArray: Vec<Option<Rc<RefCell<BasicColor>>>>, mut animationBehavior: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehavior::AnimationBehaviorDyn>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(sprite, image, basicColorArray, animationBehavior);
        this
    }
    

    // throws Exception
    pub fn getAnimationSize(&mut self) -> i32 {
        return { let java_arguments = (); crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::getSize(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
    }
    

    pub fn setBasicColorP(&mut self, mut basicColor: Option<Rc<RefCell<BasicColor>>>) {
        for index in (0..(self.basicColorArray.len() as i32)) {
            if match (&basicColor, &self.basicColorArray[(index) as usize]) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                { let java_arguments = (index.clone(),); crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::setFrame(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
                break;
            }
        }
    }
    

    pub fn getBasicColorP(&mut self) -> Option<Rc<RefCell<BasicColor>>> {
        if (self.basicColorArray.len() as i32) < { let java_arguments = (); crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::getFrame(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } {
            return { let java_index = { let java_arguments = (); crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::getFrame(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; self.basicColorArray[(java_index) as usize].clone() }.clone();
        } else {
            return ({ let java_field = jcall!(BasicColorFactory::getInstance()).WHITE.clone(); java_field }).clone();
        }
    }
    

    pub fn paintFrame(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut frame: i32, mut x: i32, mut y: i32) {
        { let java_arguments = (frame.clone(),); crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::setFrame(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        jcall!(self.sprite).setPosition(x.clone(), y.clone());
        { let java_arguments = (graphics.clone(),); crate::javax::microedition::lcdui::game::Layer::LayerDyn::paint(jcall!(self.sprite), java_arguments.0) };
    }
    

    pub fn paintXY(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) {
        jcall!(self.sprite).setPosition(x.clone(), y.clone());
        { let java_arguments = (graphics.clone(),); crate::javax::microedition::lcdui::game::Layer::LayerDyn::paint(jcall!(self.sprite), java_arguments.0) };
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        { let java_arguments = (graphics.clone(),); crate::javax::microedition::lcdui::game::Layer::LayerDyn::paint(jcall!(self.sprite), java_arguments.0) };
    }
    

    pub fn nextFrame(&mut self) {
        { let java_arguments = (); crate::javax::microedition::lcdui::game::Sprite::SpriteDyn::nextFrame(jcall!(self.sprite)) };
    }
    

    pub fn previousFrame(&mut self) {
        jcall!(self.sprite).prevFrame();
    }
    

    pub fn getSize(&mut self) -> i32 {
        return jcall!(self.sprite).getRawFrameCount();
    }
    

    pub fn setFrame(&mut self, mut frame: i32) {
        { let java_arguments = (frame.clone(),); crate::javax::microedition::lcdui::game::Sprite::SpriteDyn::setFrame(jcall!(self.sprite), java_arguments.0) };
    }
    

    pub fn getFrame(&mut self) -> i32 {
        return { let java_arguments = (); crate::javax::microedition::lcdui::game::Sprite::SpriteDyn::getFrame(jcall!(self.sprite)) };
    }
    

    pub fn isLastFrame(&mut self) -> bool {
        if ({ let java_value = { let java_arguments = (); crate::javax::microedition::lcdui::game::Sprite::SpriteDyn::getFrame(jcall!(self.sprite)) }; java_value }) == { let java_arguments = (); crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::getSize(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } - 1 {
            return true;
        } else {
            return false;
        }
    }
    

    pub fn getLastFrame(&mut self) -> i32 {
        return { let java_arguments = (); crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::getSize(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
    }
    

    pub fn setSequence(&mut self, mut sequence: Vec<i32>) {
    }
    

    pub fn getSequence(&mut self) -> Vec<i32> {
        return PrimitiveIntUtil::getArrayInstance();
    }
    

    // throws Exception
    pub fn close(&mut self) {
    }
    

    // throws Throwable
    pub fn finalize(&mut self) {
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn ColorCompositeInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn ColorCompositeInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::color::BasicColorCompositeSetterInterface::BasicColorCompositeSetterInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::color::BasicColorCompositeSetterInterface::BasicColorCompositeSetterInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::AnimationInterface::AnimationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::AnimationInterface::AnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimationInterface::IndexedAnimationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimationInterface::IndexedAnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::SequenceInterface::SequenceInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::SequenceInterface::SequenceInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::SequentialAnimationInterface::SequentialAnimationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::SequentialAnimationInterface::SequentialAnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::color::ColorCompositeInterface::ColorCompositeInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " SpriteIndexedAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::image::sprite::SpriteIndexedAnimation::SpriteIndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " SpriteIndexedAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " SpriteIndexedAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: IndexedAnimation::default_struct(),
            sprite: None,
            image: None,
            basicColorArray: Vec::new(),
        }
    }
}
impl std::ops::Deref for SpriteIndexedAnimation {
    type Target = IndexedAnimation;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for SpriteIndexedAnimation {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait SpriteIndexedAnimationDyn: crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn {
    fn as_SpriteIndexedAnimation(&self) -> &SpriteIndexedAnimation;
    fn as_SpriteIndexedAnimation_mut(&mut self) -> &mut SpriteIndexedAnimation;
    fn paintFrame(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut frame: i32, mut x: i32, mut y: i32) { SpriteIndexedAnimation::paintFrame(self.as_SpriteIndexedAnimation_mut(), graphics, frame, x, y) }
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { SpriteIndexedAnimation::paint(self.as_SpriteIndexedAnimation_mut(), graphics) }
    fn getLastFrame(&mut self) -> i32 { SpriteIndexedAnimation::getLastFrame(self.as_SpriteIndexedAnimation_mut()) }
    fn close(&mut self) { SpriteIndexedAnimation::close(self.as_SpriteIndexedAnimation_mut()) }
    fn finalize(&mut self) { SpriteIndexedAnimation::finalize(self.as_SpriteIndexedAnimation_mut()) }
}
impl SpriteIndexedAnimationDyn for SpriteIndexedAnimation {
    fn as_SpriteIndexedAnimation(&self) -> &SpriteIndexedAnimation { self }
    fn as_SpriteIndexedAnimation_mut(&mut self) -> &mut SpriteIndexedAnimation { self }
}

impl crate::org::allbinary::animation::Animation::AnimationDyn for SpriteIndexedAnimation {
    fn as_Animation(&self) -> &crate::org::allbinary::animation::Animation::Animation { &self.base.base }
    fn as_Animation_mut(&mut self) -> &mut crate::org::allbinary::animation::Animation::Animation { &mut self.base.base }
    fn nextFrame(&mut self) { Self::nextFrame(self) }
    fn paintXY(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) { Self::paintXY(self, graphics, x, y) }
    fn getBasicColorP(&mut self) -> Option<Rc<RefCell<BasicColor>>> { Self::getBasicColorP(self) }
    fn setBasicColorP(&mut self, mut basicColor: Option<Rc<RefCell<BasicColor>>>) { Self::setBasicColorP(self, basicColor) }
}
impl crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn for SpriteIndexedAnimation {
    fn as_IndexedAnimation(&self) -> &crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation { &self.base }
    fn as_IndexedAnimation_mut(&mut self) -> &mut crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation { &mut self.base }
    fn setFrame(&mut self, mut frame: i32) { Self::setFrame(self, frame) }
    fn getFrame(&mut self) -> i32 { Self::getFrame(self) }
    fn getAnimationSize(&mut self) -> i32 { Self::getAnimationSize(self) }
    fn getSize(&mut self) -> i32 { Self::getSize(self) }
    fn previousFrame(&mut self) { Self::previousFrame(self) }
    fn isLastFrame(&mut self) -> bool { Self::isLastFrame(self) }
    fn setSequence(&mut self, mut sequence: Vec<i32>) { Self::setSequence(self, sequence) }
    fn getSequence(&mut self) -> Vec<i32> { Self::getSequence(self) }
}
impl crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface for SpriteIndexedAnimation {
    fn set(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::khronos::opengles::GL::GL>>>) { crate::org::allbinary::animation::Animation::Animation::set(crate::org::allbinary::animation::Animation::AnimationDyn::as_Animation_mut(self), p1) }
}


