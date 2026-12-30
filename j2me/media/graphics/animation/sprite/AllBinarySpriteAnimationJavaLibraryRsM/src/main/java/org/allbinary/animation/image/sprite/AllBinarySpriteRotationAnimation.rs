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
use crate::javax::microedition::lcdui::Image::Image;
use crate::javax::microedition::lcdui::game::Sprite::Sprite;
use crate::org::allbinary::animation::AnimationBehavior::AnimationBehavior;
use crate::org::allbinary::direction::Direction::Direction;
use crate::org::allbinary::math::Angle::Angle;
use crate::org::allbinary::math::AngleFactory::AngleFactory;
use crate::org::allbinary::math::AngleInfo::AngleInfo;
use super::HackRotationSpriteIndexedAnimation::HackRotationSpriteIndexedAnimation;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct AllBinarySpriteRotationAnimation {
    pub base: HackRotationSpriteIndexedAnimation,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of AllBinarySpriteRotationAnimation
impl crate::java::lang::JavaCycles::JavaTrace for AllBinarySpriteRotationAnimation {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

impl crate::org::allbinary::animation::AnimationInterface::AnimationInterface for AllBinarySpriteRotationAnimation {
    fn nextFrame(&mut self) { crate::org::allbinary::animation::Animation::Animation::nextFrame(crate::org::allbinary::animation::Animation::AnimationDyn::as_Animation_mut(self)) }
    fn paintThreedXYZ(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, p2: i32, p3: i32, p4: i32) { crate::org::allbinary::animation::Animation::Animation::paintThreedXYZ(crate::org::allbinary::animation::Animation::AnimationDyn::as_Animation_mut(self), p1, p2, p3, p4) }
}
impl crate::org::allbinary::animation::IndexedAnimationInterface::IndexedAnimationInterface for AllBinarySpriteRotationAnimation {
    fn reset(&mut self) { crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation::reset(crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::as_IndexedAnimation_mut(self)) }
    fn setFrame(&mut self, mut index: i32) { Self::setFrame(self, index) }
    fn getFrame(&mut self) -> i32 { crate::org::allbinary::animation::image::sprite::HackRotationSpriteIndexedAnimation::HackRotationSpriteIndexedAnimation::getFrame(crate::org::allbinary::animation::image::sprite::HackRotationSpriteIndexedAnimation::HackRotationSpriteIndexedAnimationDyn::as_HackRotationSpriteIndexedAnimation_mut(self)) }
}
impl crate::org::allbinary::animation::SequenceInterface::SequenceInterface for AllBinarySpriteRotationAnimation {
    fn setSequence(&mut self, p1: Vec<i32>) { crate::org::allbinary::animation::image::sprite::HackRotationSpriteIndexedAnimation::HackRotationSpriteIndexedAnimation::setSequence(crate::org::allbinary::animation::image::sprite::HackRotationSpriteIndexedAnimation::HackRotationSpriteIndexedAnimationDyn::as_HackRotationSpriteIndexedAnimation_mut(self), p1) }
    fn getSequence(&mut self) -> Vec<i32> { crate::org::allbinary::animation::image::sprite::HackRotationSpriteIndexedAnimation::HackRotationSpriteIndexedAnimation::getSequence(crate::org::allbinary::animation::image::sprite::HackRotationSpriteIndexedAnimation::HackRotationSpriteIndexedAnimationDyn::as_HackRotationSpriteIndexedAnimation_mut(self)) }
}
impl crate::org::allbinary::animation::SequentialAnimationInterface::SequentialAnimationInterface for AllBinarySpriteRotationAnimation {
    fn getSize(&mut self) -> i32 { crate::org::allbinary::animation::image::sprite::HackRotationSpriteIndexedAnimation::HackRotationSpriteIndexedAnimation::getSize(crate::org::allbinary::animation::image::sprite::HackRotationSpriteIndexedAnimation::HackRotationSpriteIndexedAnimationDyn::as_HackRotationSpriteIndexedAnimation_mut(self)) }
    fn previousFrame(&mut self) { crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation::previousFrame(crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::as_IndexedAnimation_mut(self)) }
}
impl crate::org::allbinary::animation::RotationAnimationInterface::RotationAnimationInterface for AllBinarySpriteRotationAnimation {
    fn getAngleInfoP(&mut self) -> Option<Rc<RefCell<crate::org::allbinary::math::AngleInfo::AngleInfo>>> { crate::org::allbinary::animation::RotationAnimation::RotationAnimation::getAngleInfoP(crate::org::allbinary::animation::RotationAnimation::RotationAnimationDyn::as_RotationAnimation_mut(self)) }
    fn nextRotation(&mut self) { Self::nextRotation(self) }
    fn previousRotation(&mut self) { Self::previousRotation(self) }
}
impl crate::org::allbinary::direction::DirectionalInterface::DirectionalInterface for AllBinarySpriteRotationAnimation {
    fn setFrameByDirection(&mut self, mut direction: Option<Rc<RefCell<Direction>>>) { Self::setFrameByDirection(self, direction) }
    fn setFrameToAngle(&mut self, mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) { Self::setFrameToAngle(self, angle) }
    fn adjustFrameToAngle(&mut self, mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) { Self::adjustFrameToAngle(self, angle) }
    fn adjustFrame(&mut self, mut angle: i16) { Self::adjustFrame(self, angle) }
}
impl crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface for AllBinarySpriteRotationAnimation {
    fn paintXY(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, p2: i32, p3: i32) { crate::org::allbinary::animation::image::sprite::HackRotationSpriteIndexedAnimation::HackRotationSpriteIndexedAnimation::paintXY(crate::org::allbinary::animation::image::sprite::HackRotationSpriteIndexedAnimation::HackRotationSpriteIndexedAnimationDyn::as_HackRotationSpriteIndexedAnimation_mut(self), p1, p2, p3) }
}

impl AllBinarySpriteRotationAnimation {
    

    pub fn new_struct(mut sprite: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::game::Sprite::SpriteDyn>>>, mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut animationBehavior: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehavior::AnimationBehaviorDyn>>>) -> Self {
        let mut this = Self {
            base: HackRotationSpriteIndexedAnimation::new_struct(sprite.clone(), image.clone(), { let java_argument = AngleInfo::getInstance((((({ let java_value = ((({ let java_field = jcall!(AngleFactory::getInstance()).TOTAL_ANGLE.clone(); java_field })) as i32); java_value }) / jcall!(sprite).getRawFrameCount())) as i16)); java_argument }, animationBehavior.clone()),
        };
        // super(...) is in the struct literal above
        { let java_receiver = this.angleInfo.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::javax::microedition::lcdui::game::Sprite::SpriteDyn::getFrame(jcall!(this.sprite)) }; java_argument },); jcall!(java_receiver).adjustAngle(java_arguments.0); };
        this
    }

    pub fn new(mut sprite: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::game::Sprite::SpriteDyn>>>, mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut animationBehavior: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehavior::AnimationBehaviorDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(sprite, image, animationBehavior)))))
    }
    

    pub fn nextRotation(&mut self) {
        { let java_arguments = (); crate::javax::microedition::lcdui::game::Sprite::SpriteDyn::nextFrame(jcall!(self.sprite)) };
        { let java_receiver = self.angleInfo.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::javax::microedition::lcdui::game::Sprite::SpriteDyn::getFrame(jcall!(self.sprite)) }; java_argument },); jcall!(java_receiver).adjustAngle(java_arguments.0); };
    }
    

    pub fn previousRotation(&mut self) {
        jcall!(self.sprite).prevFrame();
        { let java_receiver = self.angleInfo.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::javax::microedition::lcdui::game::Sprite::SpriteDyn::getFrame(jcall!(self.sprite)) }; java_argument },); jcall!(java_receiver).adjustAngle(java_arguments.0); };
    }
    

    pub fn setFrameByDirection(&mut self, mut direction: Option<Rc<RefCell<Direction>>>) {
        let mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>> = jcall!(self.directionUtil).getFrameAngle(direction.clone());
        { let java_arguments = (angle.clone(),); crate::org::allbinary::animation::RotationAnimation::RotationAnimationDyn::adjustFrameToAngle(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::image::sprite::AllBinarySpriteRotationAnimation::AllBinarySpriteRotationAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
    }
    

    pub fn setFrameToAngle(&mut self, mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) {
        { let java_arguments = (angle.clone(),); crate::org::allbinary::animation::RotationAnimation::RotationAnimationDyn::adjustFrameToAngle(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::image::sprite::AllBinarySpriteRotationAnimation::AllBinarySpriteRotationAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
    }
    

    pub fn setFrame(&mut self, mut index: i32) {
        { let java_arguments = (index.clone(),); crate::javax::microedition::lcdui::game::Sprite::SpriteDyn::setFrame(jcall!(self.sprite), java_arguments.0) };
        { let java_receiver = self.angleInfo.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::getFrame(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::image::sprite::AllBinarySpriteRotationAnimation::AllBinarySpriteRotationAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); jcall!(java_receiver).adjustAngle(java_arguments.0); };
    }
    

    pub fn adjustFrameToAngle(&mut self, mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) {
        { let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::math::Angle::AngleDyn::getValue(jcall!(angle)) }; java_argument },); crate::org::allbinary::animation::RotationAnimation::RotationAnimationDyn::adjustFrame(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::image::sprite::AllBinarySpriteRotationAnimation::AllBinarySpriteRotationAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
    }
    

    pub fn adjustFrame(&mut self, mut angle: i16) {
        { let java_arguments = ({ let java_argument = { let java_receiver = self.frameUtil.clone(); let java_arguments = (angle.clone(), ((jcall!({ let receiver = jcall!(self.angleInfo).getAngleIncrementInfo(); receiver }).getAngleIncrement()) as i32),); let java_result = jcall!(java_receiver).getFrameForAngle(java_arguments.0, java_arguments.1); java_result }; java_argument },); crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::setFrame(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::image::sprite::AllBinarySpriteRotationAnimation::AllBinarySpriteRotationAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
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
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::RotationAnimationInterface::RotationAnimationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::RotationAnimationInterface::RotationAnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::direction::DirectionalInterface::DirectionalInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::direction::DirectionalInterface::DirectionalInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " AllBinarySpriteRotationAnimation HackRotationSpriteIndexedAnimation RotationAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::image::sprite::AllBinarySpriteRotationAnimation::AllBinarySpriteRotationAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::image::sprite::AllBinarySpriteRotationAnimation::AllBinarySpriteRotationAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::image::sprite::HackRotationSpriteIndexedAnimation::HackRotationSpriteIndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::image::sprite::HackRotationSpriteIndexedAnimation::HackRotationSpriteIndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::RotationAnimation::RotationAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::RotationAnimation::RotationAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " AllBinarySpriteRotationAnimation HackRotationSpriteIndexedAnimation RotationAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::image::sprite::HackRotationSpriteIndexedAnimation::HackRotationSpriteIndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::image::sprite::HackRotationSpriteIndexedAnimation::HackRotationSpriteIndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::RotationAnimation::RotationAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::RotationAnimation::RotationAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " AllBinarySpriteRotationAnimation HackRotationSpriteIndexedAnimation RotationAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::RotationAnimation::RotationAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::RotationAnimation::RotationAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " AllBinarySpriteRotationAnimation HackRotationSpriteIndexedAnimation RotationAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " AllBinarySpriteRotationAnimation HackRotationSpriteIndexedAnimation RotationAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: HackRotationSpriteIndexedAnimation::default_struct(),
        }
    }
}
impl std::ops::Deref for AllBinarySpriteRotationAnimation {
    type Target = HackRotationSpriteIndexedAnimation;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for AllBinarySpriteRotationAnimation {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait AllBinarySpriteRotationAnimationDyn: crate::org::allbinary::animation::image::sprite::HackRotationSpriteIndexedAnimation::HackRotationSpriteIndexedAnimationDyn {
    fn as_AllBinarySpriteRotationAnimation(&self) -> &AllBinarySpriteRotationAnimation;
    fn as_AllBinarySpriteRotationAnimation_mut(&mut self) -> &mut AllBinarySpriteRotationAnimation;
}
impl AllBinarySpriteRotationAnimationDyn for AllBinarySpriteRotationAnimation {
    fn as_AllBinarySpriteRotationAnimation(&self) -> &AllBinarySpriteRotationAnimation { self }
    fn as_AllBinarySpriteRotationAnimation_mut(&mut self) -> &mut AllBinarySpriteRotationAnimation { self }
}

impl crate::org::allbinary::animation::image::sprite::HackRotationSpriteIndexedAnimation::HackRotationSpriteIndexedAnimationDyn for AllBinarySpriteRotationAnimation {
    fn as_HackRotationSpriteIndexedAnimation(&self) -> &crate::org::allbinary::animation::image::sprite::HackRotationSpriteIndexedAnimation::HackRotationSpriteIndexedAnimation { &self.base }
    fn as_HackRotationSpriteIndexedAnimation_mut(&mut self) -> &mut crate::org::allbinary::animation::image::sprite::HackRotationSpriteIndexedAnimation::HackRotationSpriteIndexedAnimation { &mut self.base }
}
impl crate::org::allbinary::animation::Animation::AnimationDyn for AllBinarySpriteRotationAnimation {
    fn as_Animation(&self) -> &crate::org::allbinary::animation::Animation::Animation { &self.base.base.base.base }
    fn as_Animation_mut(&mut self) -> &mut crate::org::allbinary::animation::Animation::Animation { &mut self.base.base.base.base }
    fn paintXY(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, p2: i32, p3: i32) { crate::org::allbinary::animation::image::sprite::HackRotationSpriteIndexedAnimation::HackRotationSpriteIndexedAnimation::paintXY(crate::org::allbinary::animation::image::sprite::HackRotationSpriteIndexedAnimation::HackRotationSpriteIndexedAnimationDyn::as_HackRotationSpriteIndexedAnimation_mut(self), p1, p2, p3) }
}
impl crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn for AllBinarySpriteRotationAnimation {
    fn as_IndexedAnimation(&self) -> &crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation { &self.base.base.base }
    fn as_IndexedAnimation_mut(&mut self) -> &mut crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation { &mut self.base.base.base }
    fn setFrame(&mut self, mut index: i32) { Self::setFrame(self, index) }
    fn getFrame(&mut self) -> i32 { crate::org::allbinary::animation::image::sprite::HackRotationSpriteIndexedAnimation::HackRotationSpriteIndexedAnimation::getFrame(crate::org::allbinary::animation::image::sprite::HackRotationSpriteIndexedAnimation::HackRotationSpriteIndexedAnimationDyn::as_HackRotationSpriteIndexedAnimation_mut(self)) }
    fn getAnimationSize(&mut self) -> i32 { crate::org::allbinary::animation::image::sprite::HackRotationSpriteIndexedAnimation::HackRotationSpriteIndexedAnimation::getAnimationSize(crate::org::allbinary::animation::image::sprite::HackRotationSpriteIndexedAnimation::HackRotationSpriteIndexedAnimationDyn::as_HackRotationSpriteIndexedAnimation_mut(self)) }
    fn getSize(&mut self) -> i32 { crate::org::allbinary::animation::image::sprite::HackRotationSpriteIndexedAnimation::HackRotationSpriteIndexedAnimation::getSize(crate::org::allbinary::animation::image::sprite::HackRotationSpriteIndexedAnimation::HackRotationSpriteIndexedAnimationDyn::as_HackRotationSpriteIndexedAnimation_mut(self)) }
    fn setSequence(&mut self, p1: Vec<i32>) { crate::org::allbinary::animation::image::sprite::HackRotationSpriteIndexedAnimation::HackRotationSpriteIndexedAnimation::setSequence(crate::org::allbinary::animation::image::sprite::HackRotationSpriteIndexedAnimation::HackRotationSpriteIndexedAnimationDyn::as_HackRotationSpriteIndexedAnimation_mut(self), p1) }
    fn getSequence(&mut self) -> Vec<i32> { crate::org::allbinary::animation::image::sprite::HackRotationSpriteIndexedAnimation::HackRotationSpriteIndexedAnimation::getSequence(crate::org::allbinary::animation::image::sprite::HackRotationSpriteIndexedAnimation::HackRotationSpriteIndexedAnimationDyn::as_HackRotationSpriteIndexedAnimation_mut(self)) }
}
impl crate::org::allbinary::animation::RotationAnimation::RotationAnimationDyn for AllBinarySpriteRotationAnimation {
    fn as_RotationAnimation(&self) -> &crate::org::allbinary::animation::RotationAnimation::RotationAnimation { &self.base.base }
    fn as_RotationAnimation_mut(&mut self) -> &mut crate::org::allbinary::animation::RotationAnimation::RotationAnimation { &mut self.base.base }
    fn nextRotation(&mut self) { Self::nextRotation(self) }
    fn previousRotation(&mut self) { Self::previousRotation(self) }
    fn setFrameByDirection(&mut self, mut direction: Option<Rc<RefCell<Direction>>>) { Self::setFrameByDirection(self, direction) }
    fn setFrameToAngle(&mut self, mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) { Self::setFrameToAngle(self, angle) }
    fn adjustFrameToAngle(&mut self, mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) { Self::adjustFrameToAngle(self, angle) }
    fn adjustFrame(&mut self, mut angle: i16) { Self::adjustFrame(self, angle) }
}
impl crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface for AllBinarySpriteRotationAnimation {
    fn set(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::khronos::opengles::GL::GL>>>) { crate::org::allbinary::animation::Animation::Animation::set(crate::org::allbinary::animation::Animation::AnimationDyn::as_Animation_mut(self), p1) }
}


