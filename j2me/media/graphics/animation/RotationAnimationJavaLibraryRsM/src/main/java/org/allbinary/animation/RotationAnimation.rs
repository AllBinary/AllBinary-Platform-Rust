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
use crate::org::allbinary::direction::DirectionUtil::DirectionUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::math::Angle::Angle;
use crate::org::allbinary::math::AngleInfo::AngleInfo;
use crate::org::allbinary::math::FrameUtil::FrameUtil;
use crate::org::allbinary::util::CircularIndexUtil::CircularIndexUtil;
use super::IndexedAnimation::IndexedAnimation;
use super::RotationAnimationInterface::RotationAnimationInterface;
use super::AnimationBehavior::AnimationBehavior;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct RotationAnimation {
    pub base: IndexedAnimation,
    pub frameUtil: Option<Rc<RefCell<FrameUtil>>>,
    pub directionUtil: Option<Rc<RefCell<DirectionUtil>>>,
    pub angleInfo: Option<Rc<RefCell<AngleInfo>>>,
    pub circularIndexUtil: Option<Rc<RefCell<CircularIndexUtil>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of RotationAnimation
impl crate::java::lang::JavaCycles::JavaTrace for RotationAnimation {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.frameUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.directionUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.angleInfo, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.circularIndexUtil, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.frameUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.directionUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.angleInfo);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.circularIndexUtil);
    }
}

impl RotationAnimationInterface for RotationAnimation {
    fn getAngleInfoP(&mut self) -> Option<Rc<RefCell<AngleInfo>>> { Self::getAngleInfoP(self) }
    fn nextRotation(&mut self) { Self::nextRotation(self) }
    fn previousRotation(&mut self) { Self::previousRotation(self) }
}
impl crate::org::allbinary::animation::AnimationInterface::AnimationInterface for RotationAnimation {
    fn nextFrame(&mut self) { crate::org::allbinary::animation::Animation::Animation::nextFrame(crate::org::allbinary::animation::Animation::AnimationDyn::as_Animation_mut(self)) }
    fn paintThreedXYZ(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, p2: i32, p3: i32, p4: i32) { crate::org::allbinary::animation::Animation::Animation::paintThreedXYZ(crate::org::allbinary::animation::Animation::AnimationDyn::as_Animation_mut(self), p1, p2, p3, p4) }
}
impl crate::org::allbinary::animation::IndexedAnimationInterface::IndexedAnimationInterface for RotationAnimation {
    fn reset(&mut self) { crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation::reset(crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::as_IndexedAnimation_mut(self)) }
    fn setFrame(&mut self, mut index: i32) { Self::setFrame(self, index) }
    fn getFrame(&mut self) -> i32 { Self::getFrame(self) }
}
impl crate::org::allbinary::animation::SequenceInterface::SequenceInterface for RotationAnimation {
    fn setSequence(&mut self, p1: Vec<i32>) { crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation::setSequence(crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::as_IndexedAnimation_mut(self), p1) }
    fn getSequence(&mut self) -> Vec<i32> { crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation::getSequence(crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::as_IndexedAnimation_mut(self)) }
}
impl crate::org::allbinary::animation::SequentialAnimationInterface::SequentialAnimationInterface for RotationAnimation {
    fn getSize(&mut self) -> i32 { Self::getSize(self) }
    fn previousFrame(&mut self) { crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation::previousFrame(crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::as_IndexedAnimation_mut(self)) }
}
impl crate::org::allbinary::direction::DirectionalInterface::DirectionalInterface for RotationAnimation {
    fn setFrameByDirection(&mut self, mut direction: Option<Rc<RefCell<Direction>>>) { Self::setFrameByDirection(self, direction) }
    fn setFrameToAngle(&mut self, mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) { Self::setFrameToAngle(self, angle) }
    fn adjustFrameToAngle(&mut self, mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) { Self::adjustFrameToAngle(self, angle) }
    fn adjustFrame(&mut self, mut angle: i16) { Self::adjustFrame(self, angle) }
}
impl crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface for RotationAnimation {
    fn paintXY(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, p2: i32, p3: i32) { crate::org::allbinary::animation::Animation::Animation::paintXY(crate::org::allbinary::animation::Animation::AnimationDyn::as_Animation_mut(self), p1, p2, p3) }
}

impl RotationAnimation {
    

    pub fn new_struct(mut angleInfo: Option<Rc<RefCell<AngleInfo>>>, mut circularIndexUtil: Option<Rc<RefCell<CircularIndexUtil>>>, mut animationBehavior: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehavior::AnimationBehaviorDyn>>>) -> Self {
        let mut this = Self {
            base: IndexedAnimation::new_struct(animationBehavior.clone()),
            frameUtil: None,
            directionUtil: None,
            angleInfo: None,
            circularIndexUtil: None,
        };
        this.frameUtil = FrameUtil::getInstance();
        this.directionUtil = DirectionUtil::getInstance();
        // super(...) is in the struct literal above
        this.angleInfo = angleInfo.clone();
        this.circularIndexUtil = circularIndexUtil.clone();
        this
    }

    pub fn new(mut angleInfo: Option<Rc<RefCell<AngleInfo>>>, mut circularIndexUtil: Option<Rc<RefCell<CircularIndexUtil>>>, mut animationBehavior: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehavior::AnimationBehaviorDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(angleInfo, circularIndexUtil, animationBehavior)))))
    }
    

    pub fn nextRotationX(&mut self) {
    }
    

    pub fn previousRotationX(&mut self) {
    }
    

    pub fn nextRotation(&mut self) {
        { let java_receiver = self.angleInfo.clone(); let java_arguments = (jcall!(self.circularIndexUtil).next(),); jcall!(java_receiver).adjustAngle(java_arguments.0); };
    }
    

    pub fn previousRotation(&mut self) {
        { let java_receiver = self.angleInfo.clone(); let java_arguments = (jcall!(self.circularIndexUtil).previous(),); jcall!(java_receiver).adjustAngle(java_arguments.0); };
    }
    

    pub fn nextRotationZ(&mut self) {
    }
    

    pub fn previousRotationZ(&mut self) {
    }
    

    pub fn setFrame(&mut self, mut index: i32) {
        jcall!(self.circularIndexUtil).setIndex(index.clone());
        let mut newFrame: i32 = jcall!(self.circularIndexUtil).getIndex();
        jcall!(self.angleInfo).adjustAngle(newFrame.clone());
    }
    

    pub fn setFrameByDirection(&mut self, mut direction: Option<Rc<RefCell<Direction>>>) {
        let mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>> = jcall!(self.directionUtil).getFrameAngle(direction.clone());
        { let java_arguments = (angle.clone(),); crate::org::allbinary::animation::RotationAnimation::RotationAnimationDyn::adjustFrameToAngle(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::RotationAnimation::RotationAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
    }
    

    pub fn setFrameToAngle(&mut self, mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) {
        { let java_arguments = (angle.clone(),); crate::org::allbinary::animation::RotationAnimation::RotationAnimationDyn::adjustFrameToAngle(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::RotationAnimation::RotationAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
    }
    

    pub fn adjustFrameToAngle(&mut self, mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) {
        { let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::math::Angle::AngleDyn::getValue(jcall!(angle)) }; java_argument },); crate::org::allbinary::animation::RotationAnimation::RotationAnimationDyn::adjustFrame(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::RotationAnimation::RotationAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
    }
    

    pub fn adjustFrame(&mut self, mut angle: i16) {
        { let java_arguments = ({ let java_argument = { let java_receiver = self.frameUtil.clone(); let java_arguments = (angle.clone(), ((jcall!({ let receiver = jcall!(self.angleInfo).getAngleIncrementInfo(); receiver }).getAngleIncrement()) as i32),); let java_result = jcall!(java_receiver).getFrameForAngle(java_arguments.0, java_arguments.1); java_result }; java_argument },); crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::setFrame(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::RotationAnimation::RotationAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
    }
    

    pub fn getFrame(&mut self) -> i32 {
        return jcall!(self.circularIndexUtil).getIndex();
    }
    

    pub fn getSize(&mut self) -> i32 {
        return jcall!(self.circularIndexUtil).getSize();
    }
    

    pub fn getAngleInfoP(&mut self) -> Option<Rc<RefCell<AngleInfo>>> {
        return self.angleInfo.clone();
    }
    

    pub fn toString(&mut self) -> String {
        return jcall!(StringMaker::new()).append({ let java_argument = self.base.toString(); java_argument }).append(String::from("circularIndexUtil: ")).append({ let java_argument = jcall!(self.circularIndexUtil).toString(); java_argument }).append(String::from("angleInfo: ")).append({ let java_argument = jcall!(self.angleInfo).toString(); java_argument }).toString();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn RotationAnimationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn RotationAnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::AnimationInterface::AnimationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::AnimationInterface::AnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimationInterface::IndexedAnimationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimationInterface::IndexedAnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::SequenceInterface::SequenceInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::SequenceInterface::SequenceInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::SequentialAnimationInterface::SequentialAnimationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::SequentialAnimationInterface::SequentialAnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::direction::DirectionalInterface::DirectionalInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::direction::DirectionalInterface::DirectionalInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::RotationAnimationInterface::RotationAnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " RotationAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::RotationAnimation::RotationAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::RotationAnimation::RotationAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " RotationAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " RotationAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: IndexedAnimation::default_struct(),
            frameUtil: None,
            directionUtil: None,
            angleInfo: None,
            circularIndexUtil: None,
        }
    }
}
impl std::ops::Deref for RotationAnimation {
    type Target = IndexedAnimation;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for RotationAnimation {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait RotationAnimationDyn: crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn {
    fn as_RotationAnimation(&self) -> &RotationAnimation;
    fn as_RotationAnimation_mut(&mut self) -> &mut RotationAnimation;
    fn nextRotationX(&mut self) { RotationAnimation::nextRotationX(self.as_RotationAnimation_mut()) }
    fn previousRotationX(&mut self) { RotationAnimation::previousRotationX(self.as_RotationAnimation_mut()) }
    fn nextRotation(&mut self) { RotationAnimation::nextRotation(self.as_RotationAnimation_mut()) }
    fn previousRotation(&mut self) { RotationAnimation::previousRotation(self.as_RotationAnimation_mut()) }
    fn nextRotationZ(&mut self) { RotationAnimation::nextRotationZ(self.as_RotationAnimation_mut()) }
    fn previousRotationZ(&mut self) { RotationAnimation::previousRotationZ(self.as_RotationAnimation_mut()) }
    fn setFrameByDirection(&mut self, mut direction: Option<Rc<RefCell<Direction>>>) { RotationAnimation::setFrameByDirection(self.as_RotationAnimation_mut(), direction) }
    fn setFrameToAngle(&mut self, mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) { RotationAnimation::setFrameToAngle(self.as_RotationAnimation_mut(), angle) }
    fn adjustFrameToAngle(&mut self, mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) { RotationAnimation::adjustFrameToAngle(self.as_RotationAnimation_mut(), angle) }
    fn adjustFrame(&mut self, mut angle: i16) { RotationAnimation::adjustFrame(self.as_RotationAnimation_mut(), angle) }
    fn getAngleInfoP(&mut self) -> Option<Rc<RefCell<AngleInfo>>> { RotationAnimation::getAngleInfoP(self.as_RotationAnimation_mut()) }
}
impl RotationAnimationDyn for RotationAnimation {
    fn as_RotationAnimation(&self) -> &RotationAnimation { self }
    fn as_RotationAnimation_mut(&mut self) -> &mut RotationAnimation { self }
}

impl crate::org::allbinary::animation::Animation::AnimationDyn for RotationAnimation {
    fn as_Animation(&self) -> &crate::org::allbinary::animation::Animation::Animation { &self.base.base }
    fn as_Animation_mut(&mut self) -> &mut crate::org::allbinary::animation::Animation::Animation { &mut self.base.base }
}
impl crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn for RotationAnimation {
    fn as_IndexedAnimation(&self) -> &crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation { &self.base }
    fn as_IndexedAnimation_mut(&mut self) -> &mut crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation { &mut self.base }
    fn setFrame(&mut self, mut index: i32) { Self::setFrame(self, index) }
    fn getFrame(&mut self) -> i32 { Self::getFrame(self) }
    fn getSize(&mut self) -> i32 { Self::getSize(self) }
}
impl crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface for RotationAnimation {
    fn set(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::khronos::opengles::GL::GL>>>) { crate::org::allbinary::animation::Animation::Animation::set(crate::org::allbinary::animation::Animation::AnimationDyn::as_Animation_mut(self), p1) }
}


