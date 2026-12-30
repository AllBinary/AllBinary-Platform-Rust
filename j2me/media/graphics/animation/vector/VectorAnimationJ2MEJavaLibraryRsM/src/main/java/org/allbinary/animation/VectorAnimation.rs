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
use crate::javax::microedition::lcdui::NullImage::NullImage;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use crate::org::allbinary::logic::NullUtil::NullUtil;
use crate::org::allbinary::logic::math::PrimitiveIntUtil::PrimitiveIntUtil;
use crate::org::allbinary::util::CircularIndexUtil::CircularIndexUtil;
use crate::java::lang::Exception::*;
use super::IndexedAnimation::IndexedAnimation;
use super::VectorAnimationInterface::VectorAnimationInterface;
use super::AnimationBehavior::AnimationBehavior;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct VectorAnimation {
    pub base: IndexedAnimation,
    pub currentPoints: Vec<Vec<Vec<i32>>>,
    pub circularIndexUtil: Option<Rc<RefCell<CircularIndexUtil>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of VectorAnimation
impl crate::java::lang::JavaCycles::JavaTrace for VectorAnimation {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.circularIndexUtil, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.circularIndexUtil);
    }
}

impl VectorAnimationInterface for VectorAnimation {
    fn getPoints(&mut self, mut frame: i32) -> Vec<Vec<i32>> { Self::getPoints(self, frame) }
}
impl crate::org::allbinary::animation::AnimationInterface::AnimationInterface for VectorAnimation {
    fn nextFrame(&mut self) { Self::nextFrame(self) }
    fn paintThreedXYZ(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, p2: i32, p3: i32, p4: i32) { crate::org::allbinary::animation::Animation::Animation::paintThreedXYZ(crate::org::allbinary::animation::Animation::AnimationDyn::as_Animation_mut(self), p1, p2, p3, p4) }
}
impl crate::org::allbinary::animation::IndexedAnimationInterface::IndexedAnimationInterface for VectorAnimation {
    fn reset(&mut self) { crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation::reset(crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::as_IndexedAnimation_mut(self)) }
    fn setFrame(&mut self, mut index: i32) { Self::setFrame(self, index) }
    fn getFrame(&mut self) -> i32 { Self::getFrame(self) }
}
impl crate::org::allbinary::animation::SequenceInterface::SequenceInterface for VectorAnimation {
    fn setSequence(&mut self, mut sequence: Vec<i32>) { Self::setSequence(self, sequence) }
    fn getSequence(&mut self) -> Vec<i32> { Self::getSequence(self) }
}
impl crate::org::allbinary::animation::SequentialAnimationInterface::SequentialAnimationInterface for VectorAnimation {
    fn getSize(&mut self) -> i32 { Self::getSize(self) }
    fn previousFrame(&mut self) { Self::previousFrame(self) }
}
impl crate::org::allbinary::graphics::color::BasicColorCompositeSetterInterface::BasicColorCompositeSetterInterface for VectorAnimation {
    fn setBasicColorP(&mut self, mut basicColor: Option<Rc<RefCell<BasicColor>>>) { Self::setBasicColorP(self, basicColor) }
}
impl crate::org::allbinary::graphics::color::ColorCompositeInterface::ColorCompositeInterface for VectorAnimation {
    fn getBasicColorP(&mut self) -> Option<Rc<RefCell<BasicColor>>> { Self::getBasicColorP(self) }
}
impl crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface for VectorAnimation {
    fn paintXY(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) { Self::paintXY(self, graphics, x, y) }
}

impl VectorAnimation {
    

    pub fn createVectorAnimation(mut currentPoints2: Vec<Vec<i32>>, mut basicColor: Option<Rc<RefCell<BasicColor>>>, mut animationBehavior: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehavior::AnimationBehaviorDyn>>>) -> Option<Rc<RefCell<dyn VectorAnimationDyn>>> {
        let mut currentPoints: Vec<Vec<Vec<i32>>> = vec![vec![vec![0; (2) as usize]; ((currentPoints2.len() as i32)) as usize]; (1) as usize];
        let mut size: i32 = (currentPoints2.len() as i32).clone();
        for index in (0..size) {
            currentPoints[(0) as usize][(index) as usize][(0) as usize] = { let java_value = (currentPoints2[(index) as usize][(0) as usize]).clone(); java_value }.clone();
            currentPoints[(0) as usize][(index) as usize][(1) as usize] = { let java_value = (currentPoints2[(index) as usize][(1) as usize]).clone(); java_value }.clone();
        }
        return VectorAnimation::new(currentPoints.clone(), basicColor.clone(), animationBehavior.clone()).map(|reference| reference as Rc<RefCell<dyn VectorAnimationDyn>>);
    }
    

    pub fn new_struct(mut currentPoints: Vec<Vec<Vec<i32>>>, mut basicColor: Option<Rc<RefCell<BasicColor>>>, mut animationBehavior: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehavior::AnimationBehaviorDyn>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(currentPoints, basicColor, animationBehavior);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut currentPoints: Vec<Vec<Vec<i32>>>, mut basicColor: Option<Rc<RefCell<BasicColor>>>, mut animationBehavior: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehavior::AnimationBehaviorDyn>>>) {
        let this: &mut Self = self;
    this.base = IndexedAnimation::new_struct(animationBehavior.clone());
        this.currentPoints = ({ let java_field = jcall!(NullUtil::getInstance()).NULL_INT_ARRAY_ARRAY_ARRAY.clone(); java_field }).clone();
        this.circularIndexUtil = CircularIndexUtil::createInstance(0);
        // super(...) is in the struct literal above
        { let java_arguments = (currentPoints.clone(),); crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn::setPoints(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0) };
        { let java_arguments = (basicColor.clone(),); crate::org::allbinary::animation::Animation::AnimationDyn::setBasicColorP(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0) };
    }

    pub fn new(mut currentPoints: Vec<Vec<Vec<i32>>>, mut basicColor: Option<Rc<RefCell<BasicColor>>>, mut animationBehavior: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehavior::AnimationBehaviorDyn>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(currentPoints, basicColor, animationBehavior);
        this
    }
    

    pub fn setBasicColorP(&mut self, mut basicColor: Option<Rc<RefCell<BasicColor>>>) {
        let mut changed: bool = false;
        if ({ let java_value = crate::java::lang::JavaSelf::java_is_null(&({ let java_arguments = (); crate::org::allbinary::animation::Animation::AnimationDyn::getBasicColorP(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) })); java_value }) || ({ let java_value = jcall!({ let java_arguments = (); crate::org::allbinary::animation::Animation::AnimationDyn::getBasicColorP(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).intValue(); java_value }) != ({ let java_value = jcall!(basicColor).intValue(); java_value }) {
            changed = true;
        }
        { let java_arguments = (basicColor.clone(),); self.base.setBasicColorP(java_arguments.0) };
        if changed {
            { let java_arguments = (); crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn::updateModifiers(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        }
    }
    

    pub fn changeBasicColor(&mut self, mut basicColor: Option<Rc<RefCell<BasicColor>>>) {
        let mut changed: bool = false;
        if ({ let java_value = crate::java::lang::JavaSelf::java_is_null(&({ let java_arguments = (); crate::org::allbinary::animation::Animation::AnimationDyn::getChangeBasicColor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) })); java_value }) || ({ let java_value = jcall!({ let java_arguments = (); crate::org::allbinary::animation::Animation::AnimationDyn::getChangeBasicColor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).intValue(); java_value }) != ({ let java_value = jcall!(basicColor).intValue(); java_value }) {
            changed = true;
        }
        { let java_arguments = (basicColor.clone(),); self.base.changeBasicColor(java_arguments.0) };
        if changed {
            { let java_arguments = (); crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn::updateModifiers(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        }
    }
    

    pub fn setAlpha(&mut self, mut alpha: i32) {
        let mut changed: bool = false;
        if self.alphaP != alpha {
            changed = true;
        }
        { let java_arguments = (alpha.clone(),); self.base.setAlpha(java_arguments.0) };
        if changed {
            { let java_arguments = (); crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn::updateModifiers(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        }
    }
    

    pub fn setScale(&mut self, mut scaleX: f32, mut scaleY: f32) {
    }
    

    pub fn setMaxScale(&mut self, mut maxScaleX: f32, mut maxScaleY: f32) {
    }
    

    pub fn updateModifiers(&mut self) {
    }
    

    // throws Exception
    pub fn getAnimationSize(&mut self) -> i32 {
        return { let java_arguments = (); crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::getSize(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
    }
    

    pub fn getSize(&mut self) -> i32 {
        return (self.currentPoints.len() as i32).clone();
    }
    

    pub fn setSequence(&mut self, mut sequence: Vec<i32>) {
    }
    

    pub fn getSequence(&mut self) -> Vec<i32> {
        return PrimitiveIntUtil::getArrayInstance();
    }
    

    pub fn nextFrame(&mut self) {
        jcall!(self.circularIndexUtil).next();
    }
    

    pub fn previousFrame(&mut self) {
        jcall!(self.circularIndexUtil).previous();
    }
    

    pub fn paintVectors(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut nextPointX: i32 = 0;
            let mut nextPointY: i32 = 0;
            let mut nextPoint: Vec<i32> = Vec::new();
            let mut point: Vec<i32> = Vec::new();
            let mut currentPointsFrame: Vec<Vec<i32>> = self.currentPoints[(jcall!(self.circularIndexUtil).getIndex()) as usize].clone();
            let mut size: i32 = (currentPointsFrame.len() as i32).clone();
            let mut index: i32 = size - 2;
            while { index -= 1; index } >= 0 {
                nextPoint = { let java_value = (currentPointsFrame[(index) as usize]).clone(); java_value }.clone();
                point = { let java_value = (currentPointsFrame[(index + 1) as usize]).clone(); java_value }.clone();
                nextPointX = { let java_value = (nextPoint[(0) as usize]).clone(); java_value }.clone();
                nextPointY = { let java_value = (nextPoint[(1) as usize]).clone(); java_value }.clone();
                if nextPointX != 1000 {
                    jcall!(graphics).drawLine(point[(0) as usize] + x, point[(1) as usize] + y, nextPointX + x, nextPointY + y);
                } else {
                    index -= 1;
                }
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("paintVectors"), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn paintXY(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) {
        jcall!(self.basicSetColorUtil).setBasicColorP(graphics.clone(), self.basicColor.clone());
        { let java_arguments = (graphics.clone(), x.clone(), y.clone(),); crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn::paintVectors(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1, java_arguments.2) };
    }
    

    pub fn getFrame(&mut self) -> i32 {
        return jcall!(self.circularIndexUtil).getIndex();
    }
    

    pub fn setFrame(&mut self, mut index: i32) {
        jcall!(self.circularIndexUtil).setIndex(index.clone());
    }
    

    pub fn getPoints(&mut self, mut frame: i32) -> Vec<Vec<i32>> {
        return self.currentPoints[(frame) as usize].clone();
    }
    

    pub fn setPoints(&mut self, mut currentPoints: Vec<Vec<Vec<i32>>>) {
        self.currentPoints = currentPoints.clone();
        self.circularIndexUtil = { let java_value = (CircularIndexUtil::createInstance((currentPoints.len() as i32).clone())).clone(); java_value };
    }
    

    pub fn getBasicColorP(&mut self) -> Option<Rc<RefCell<BasicColor>>> {
        return self.base.getBasicColorP();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn VectorAnimationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn VectorAnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::AnimationInterface::AnimationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::AnimationInterface::AnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimationInterface::IndexedAnimationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimationInterface::IndexedAnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::SequenceInterface::SequenceInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::SequenceInterface::SequenceInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::SequentialAnimationInterface::SequentialAnimationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::SequentialAnimationInterface::SequentialAnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::color::BasicColorCompositeSetterInterface::BasicColorCompositeSetterInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::color::BasicColorCompositeSetterInterface::BasicColorCompositeSetterInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::color::ColorCompositeInterface::ColorCompositeInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::color::ColorCompositeInterface::ColorCompositeInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::VectorAnimationInterface::VectorAnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " VectorAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::VectorAnimation::VectorAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " VectorAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " VectorAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: IndexedAnimation::default_struct(),
            currentPoints: Vec::new(),
            circularIndexUtil: None,
        }
    }
}
impl std::ops::Deref for VectorAnimation {
    type Target = IndexedAnimation;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for VectorAnimation {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait VectorAnimationDyn: crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn {
    fn as_VectorAnimation(&self) -> &VectorAnimation;
    fn as_VectorAnimation_mut(&mut self) -> &mut VectorAnimation;
    fn updateModifiers(&mut self) { VectorAnimation::updateModifiers(self.as_VectorAnimation_mut()) }
    fn paintVectors(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) { VectorAnimation::paintVectors(self.as_VectorAnimation_mut(), graphics, x, y) }
    fn getPoints(&mut self, mut frame: i32) -> Vec<Vec<i32>> { VectorAnimation::getPoints(self.as_VectorAnimation_mut(), frame) }
    fn setPoints(&mut self, mut currentPoints: Vec<Vec<Vec<i32>>>) { VectorAnimation::setPoints(self.as_VectorAnimation_mut(), currentPoints) }
}
impl VectorAnimationDyn for VectorAnimation {
    fn as_VectorAnimation(&self) -> &VectorAnimation { self }
    fn as_VectorAnimation_mut(&mut self) -> &mut VectorAnimation { self }
}

impl crate::org::allbinary::animation::Animation::AnimationDyn for VectorAnimation {
    fn as_Animation(&self) -> &crate::org::allbinary::animation::Animation::Animation { &self.base.base }
    fn as_Animation_mut(&mut self) -> &mut crate::org::allbinary::animation::Animation::Animation { &mut self.base.base }
    fn setAlpha(&mut self, mut alpha: i32) { Self::setAlpha(self, alpha) }
    fn nextFrame(&mut self) { Self::nextFrame(self) }
    fn paintXY(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) { Self::paintXY(self, graphics, x, y) }
    fn getBasicColorP(&mut self) -> Option<Rc<RefCell<BasicColor>>> { Self::getBasicColorP(self) }
    fn setBasicColorP(&mut self, mut basicColor: Option<Rc<RefCell<BasicColor>>>) { Self::setBasicColorP(self, basicColor) }
    fn changeBasicColor(&mut self, mut basicColor: Option<Rc<RefCell<BasicColor>>>) { Self::changeBasicColor(self, basicColor) }
    fn setScale(&mut self, mut scaleX: f32, mut scaleY: f32) { Self::setScale(self, scaleX, scaleY) }
    fn setMaxScale(&mut self, mut maxScaleX: f32, mut maxScaleY: f32) { Self::setMaxScale(self, maxScaleX, maxScaleY) }
}
impl crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn for VectorAnimation {
    fn as_IndexedAnimation(&self) -> &crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation { &self.base }
    fn as_IndexedAnimation_mut(&mut self) -> &mut crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation { &mut self.base }
    fn setFrame(&mut self, mut index: i32) { Self::setFrame(self, index) }
    fn getFrame(&mut self) -> i32 { Self::getFrame(self) }
    fn getAnimationSize(&mut self) -> i32 { Self::getAnimationSize(self) }
    fn getSize(&mut self) -> i32 { Self::getSize(self) }
    fn previousFrame(&mut self) { Self::previousFrame(self) }
    fn setSequence(&mut self, mut sequence: Vec<i32>) { Self::setSequence(self, sequence) }
    fn getSequence(&mut self) -> Vec<i32> { Self::getSequence(self) }
}
impl crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface for VectorAnimation {
    fn set(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::khronos::opengles::GL::GL>>>) { crate::org::allbinary::animation::Animation::Animation::set(crate::org::allbinary::animation::Animation::AnimationDyn::as_Animation_mut(self), p1) }
}


