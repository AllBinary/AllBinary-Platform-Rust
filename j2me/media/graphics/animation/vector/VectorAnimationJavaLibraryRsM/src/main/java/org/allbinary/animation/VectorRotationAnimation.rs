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
use crate::org::allbinary::direction::Direction::Direction;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use crate::org::allbinary::math::Angle::Angle;
use crate::org::allbinary::math::AngleFactory::AngleFactory;
use crate::org::allbinary::math::AngleInfo::AngleInfo;
use crate::java::lang::Exception::*;
use super::VectorBaseRotationAnimation::VectorBaseRotationAnimation;
use super::AnimationBehavior::AnimationBehavior;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct VectorRotationAnimation {
    pub base: VectorBaseRotationAnimation,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of VectorRotationAnimation
impl crate::java::lang::JavaCycles::JavaTrace for VectorRotationAnimation {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

impl crate::org::allbinary::animation::RotationAnimationInterface::RotationAnimationInterface for VectorRotationAnimation {
    fn getAngleInfoP(&mut self) -> Option<Rc<RefCell<crate::org::allbinary::math::AngleInfo::AngleInfo>>> { crate::org::allbinary::animation::RotationAnimation::RotationAnimation::getAngleInfoP(crate::org::allbinary::animation::RotationAnimation::RotationAnimationDyn::as_RotationAnimation_mut(self)) }
    fn nextRotation(&mut self) { crate::org::allbinary::animation::RotationAnimation::RotationAnimation::nextRotation(crate::org::allbinary::animation::RotationAnimation::RotationAnimationDyn::as_RotationAnimation_mut(self)) }
    fn previousRotation(&mut self) { crate::org::allbinary::animation::RotationAnimation::RotationAnimation::previousRotation(crate::org::allbinary::animation::RotationAnimation::RotationAnimationDyn::as_RotationAnimation_mut(self)) }
}
impl crate::org::allbinary::animation::AnimationInterface::AnimationInterface for VectorRotationAnimation {
    fn nextFrame(&mut self) { crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimation::nextFrame(crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimationDyn::as_VectorBaseRotationAnimation_mut(self)) }
    fn paintThreedXYZ(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, p2: i32, p3: i32, p4: i32) { crate::org::allbinary::animation::Animation::Animation::paintThreedXYZ(crate::org::allbinary::animation::Animation::AnimationDyn::as_Animation_mut(self), p1, p2, p3, p4) }
}
impl crate::org::allbinary::animation::IndexedAnimationInterface::IndexedAnimationInterface for VectorRotationAnimation {
    fn reset(&mut self) { crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation::reset(crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::as_IndexedAnimation_mut(self)) }
    fn setFrame(&mut self, mut index: i32) { Self::setFrame(self, index) }
    fn getFrame(&mut self) -> i32 { crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimation::getFrame(crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimationDyn::as_VectorBaseRotationAnimation_mut(self)) }
}
impl crate::org::allbinary::animation::SequenceInterface::SequenceInterface for VectorRotationAnimation {
    fn setSequence(&mut self, p1: Vec<i32>) { crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimation::setSequence(crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimationDyn::as_VectorBaseRotationAnimation_mut(self), p1) }
    fn getSequence(&mut self) -> Vec<i32> { crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimation::getSequence(crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimationDyn::as_VectorBaseRotationAnimation_mut(self)) }
}
impl crate::org::allbinary::animation::SequentialAnimationInterface::SequentialAnimationInterface for VectorRotationAnimation {
    fn getSize(&mut self) -> i32 { crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimation::getSize(crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimationDyn::as_VectorBaseRotationAnimation_mut(self)) }
    fn previousFrame(&mut self) { crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimation::previousFrame(crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimationDyn::as_VectorBaseRotationAnimation_mut(self)) }
}
impl crate::org::allbinary::animation::VectorAnimationInterface::VectorAnimationInterface for VectorRotationAnimation {
    fn getPoints(&mut self, p1: i32) -> Vec<Vec<i32>> { crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimation::getPoints(crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimationDyn::as_VectorBaseRotationAnimation_mut(self), p1) }
}
impl crate::org::allbinary::graphics::color::BasicColorCompositeSetterInterface::BasicColorCompositeSetterInterface for VectorRotationAnimation {
    fn setBasicColorP(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::graphics::color::BasicColor::BasicColor>>>) { crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimation::setBasicColorP(crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimationDyn::as_VectorBaseRotationAnimation_mut(self), p1) }
}
impl crate::org::allbinary::graphics::color::ColorCompositeInterface::ColorCompositeInterface for VectorRotationAnimation {
    fn getBasicColorP(&mut self) -> Option<Rc<RefCell<crate::org::allbinary::graphics::color::BasicColor::BasicColor>>> { crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimation::getBasicColorP(crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimationDyn::as_VectorBaseRotationAnimation_mut(self)) }
}
impl crate::org::allbinary::direction::DirectionalInterface::DirectionalInterface for VectorRotationAnimation {
    fn setFrameByDirection(&mut self, mut direction: Option<Rc<RefCell<Direction>>>) { Self::setFrameByDirection(self, direction) }
    fn setFrameToAngle(&mut self, mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) { Self::setFrameToAngle(self, angle) }
    fn adjustFrameToAngle(&mut self, mut newAngle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) { Self::adjustFrameToAngle(self, newAngle) }
    fn adjustFrame(&mut self, mut newAngle: i16) { Self::adjustFrame(self, newAngle) }
}
impl crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface for VectorRotationAnimation {
    fn paintXY(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, p2: i32, p3: i32) { crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimation::paintXY(crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimationDyn::as_VectorBaseRotationAnimation_mut(self), p1, p2, p3) }
}

impl VectorRotationAnimation {
    

    pub fn new_struct(mut currentPoints: Vec<Vec<Vec<i32>>>, mut basicColor: Option<Rc<RefCell<BasicColor>>>, mut animationBehavior: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehavior::AnimationBehaviorDyn>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(currentPoints, basicColor, animationBehavior);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut currentPoints: Vec<Vec<Vec<i32>>>, mut basicColor: Option<Rc<RefCell<BasicColor>>>, mut animationBehavior: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehavior::AnimationBehaviorDyn>>>) {
        let this: &mut Self = self;
    this.base.init_struct({ let java_argument = AngleInfo::getInstance((((((({ let java_field = jcall!(AngleFactory::getInstance()).TOTAL_ANGLE.clone(); java_field })) as i32) / (currentPoints.len() as i32))) as i16)); java_argument }, currentPoints.clone(), basicColor.clone(), animationBehavior.clone());
        // super(...) is in the struct literal above
        { let java_receiver = this.angleInfo.clone(); let java_arguments = ({ let java_argument = this.getFrame(); java_argument },); jcall!(java_receiver).adjustAngle(java_arguments.0); };
    }

    pub fn new(mut currentPoints: Vec<Vec<Vec<i32>>>, mut basicColor: Option<Rc<RefCell<BasicColor>>>, mut animationBehavior: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehavior::AnimationBehaviorDyn>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(currentPoints, basicColor, animationBehavior);
        this
    }
    

    pub fn setFrameByDirection(&mut self, mut direction: Option<Rc<RefCell<Direction>>>) {
        let mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>> = jcall!(self.directionUtil).getFrameAngle(direction.clone());
        self.adjustFrameToAngle(angle.clone());
    }
    

    pub fn setFrameToAngle(&mut self, mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) {
        self.adjustFrameToAngle(angle.clone());
    }
    

    pub fn setFrame(&mut self, mut index: i32) {
        { let java_arguments = (index.clone(),); self.base.setFrame(java_arguments.0) };
        { let java_receiver = self.angleInfo.clone(); let java_arguments = ({ let java_argument = self.getFrame(); java_argument },); jcall!(java_receiver).adjustAngle(java_arguments.0); };
    }
    

    pub fn adjustFrame(&mut self, mut newAngle: i16) {
        { let java_arguments = ({ let java_argument = { let java_receiver = self.frameUtil.clone(); let java_arguments = (newAngle.clone(), ((jcall!(jcall!(self.angleInfo).getAngleIncrementInfo()).getAngleIncrement()) as i32),); let java_result = jcall!(java_receiver).getFrameForAngle(java_arguments.0, java_arguments.1); java_result }; java_argument },); self.setFrame(java_arguments.0) };
    }
    

    pub fn adjustFrameToAngle(&mut self, mut newAngle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) {
        { let java_arguments = ({ let java_argument = jcall!(newAngle).getValue(); java_argument },); self.adjustFrame(java_arguments.0) };
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::RotationAnimationInterface::RotationAnimationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::RotationAnimationInterface::RotationAnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::AnimationInterface::AnimationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::AnimationInterface::AnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimationInterface::IndexedAnimationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimationInterface::IndexedAnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::SequenceInterface::SequenceInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::SequenceInterface::SequenceInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::SequentialAnimationInterface::SequentialAnimationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::SequentialAnimationInterface::SequentialAnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::VectorAnimationInterface::VectorAnimationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::VectorAnimationInterface::VectorAnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::color::BasicColorCompositeSetterInterface::BasicColorCompositeSetterInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::color::BasicColorCompositeSetterInterface::BasicColorCompositeSetterInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::color::ColorCompositeInterface::ColorCompositeInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::color::ColorCompositeInterface::ColorCompositeInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::direction::DirectionalInterface::DirectionalInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::direction::DirectionalInterface::DirectionalInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " VectorRotationAnimation VectorBaseRotationAnimation RotationAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::RotationAnimation::RotationAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::RotationAnimation::RotationAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " VectorRotationAnimation VectorBaseRotationAnimation RotationAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::RotationAnimation::RotationAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::RotationAnimation::RotationAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " VectorRotationAnimation VectorBaseRotationAnimation RotationAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::RotationAnimation::RotationAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::RotationAnimation::RotationAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " VectorRotationAnimation VectorBaseRotationAnimation RotationAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " VectorRotationAnimation VectorBaseRotationAnimation RotationAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: VectorBaseRotationAnimation::default_struct(),
        }
    }
}
impl std::ops::Deref for VectorRotationAnimation {
    type Target = VectorBaseRotationAnimation;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for VectorRotationAnimation {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::animation::RotationAnimation::RotationAnimationDyn for VectorRotationAnimation {
    fn as_RotationAnimation(&self) -> &crate::org::allbinary::animation::RotationAnimation::RotationAnimation { &self.base.base }
    fn as_RotationAnimation_mut(&mut self) -> &mut crate::org::allbinary::animation::RotationAnimation::RotationAnimation { &mut self.base.base }
    fn setFrameByDirection(&mut self, mut direction: Option<Rc<RefCell<Direction>>>) { Self::setFrameByDirection(self, direction) }
    fn setFrameToAngle(&mut self, mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) { Self::setFrameToAngle(self, angle) }
    fn adjustFrameToAngle(&mut self, mut newAngle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) { Self::adjustFrameToAngle(self, newAngle) }
    fn adjustFrame(&mut self, mut newAngle: i16) { Self::adjustFrame(self, newAngle) }
}
impl crate::org::allbinary::animation::Animation::AnimationDyn for VectorRotationAnimation {
    fn as_Animation(&self) -> &crate::org::allbinary::animation::Animation::Animation { &self.base.base.base.base }
    fn as_Animation_mut(&mut self) -> &mut crate::org::allbinary::animation::Animation::Animation { &mut self.base.base.base.base }
    fn nextFrame(&mut self) { crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimation::nextFrame(crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimationDyn::as_VectorBaseRotationAnimation_mut(self)) }
    fn paintXY(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, p2: i32, p3: i32) { crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimation::paintXY(crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimationDyn::as_VectorBaseRotationAnimation_mut(self), p1, p2, p3) }
    fn getBasicColorP(&mut self) -> Option<Rc<RefCell<crate::org::allbinary::graphics::color::BasicColor::BasicColor>>> { crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimation::getBasicColorP(crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimationDyn::as_VectorBaseRotationAnimation_mut(self)) }
    fn setBasicColorP(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::graphics::color::BasicColor::BasicColor>>>) { crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimation::setBasicColorP(crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimationDyn::as_VectorBaseRotationAnimation_mut(self), p1) }
}
impl crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn for VectorRotationAnimation {
    fn as_IndexedAnimation(&self) -> &crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation { &self.base.base.base }
    fn as_IndexedAnimation_mut(&mut self) -> &mut crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation { &mut self.base.base.base }
    fn setFrame(&mut self, mut index: i32) { Self::setFrame(self, index) }
    fn getFrame(&mut self) -> i32 { crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimation::getFrame(crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimationDyn::as_VectorBaseRotationAnimation_mut(self)) }
    fn getAnimationSize(&mut self) -> i32 { crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimation::getAnimationSize(crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimationDyn::as_VectorBaseRotationAnimation_mut(self)) }
    fn getSize(&mut self) -> i32 { crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimation::getSize(crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimationDyn::as_VectorBaseRotationAnimation_mut(self)) }
    fn previousFrame(&mut self) { crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimation::previousFrame(crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimationDyn::as_VectorBaseRotationAnimation_mut(self)) }
    fn setSequence(&mut self, p1: Vec<i32>) { crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimation::setSequence(crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimationDyn::as_VectorBaseRotationAnimation_mut(self), p1) }
    fn getSequence(&mut self) -> Vec<i32> { crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimation::getSequence(crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimationDyn::as_VectorBaseRotationAnimation_mut(self)) }
}
impl crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimationDyn for VectorRotationAnimation {
    fn as_VectorBaseRotationAnimation(&self) -> &crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimation { &self.base }
    fn as_VectorBaseRotationAnimation_mut(&mut self) -> &mut crate::org::allbinary::animation::VectorBaseRotationAnimation::VectorBaseRotationAnimation { &mut self.base }
}
impl crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface for VectorRotationAnimation {
    fn set(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::khronos::opengles::GL::GL>>>) { crate::org::allbinary::animation::Animation::Animation::set(crate::org::allbinary::animation::Animation::AnimationDyn::as_Animation_mut(self), p1) }
}


