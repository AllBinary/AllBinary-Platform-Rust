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
// package org.allbinary.animation.special
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::animation::AnimationBehavior::AnimationBehavior;
use crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation;
use crate::org::allbinary::animation::IndexedAnimationBehavior::IndexedAnimationBehavior;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use crate::org::allbinary::graphics::color::BasicColorFactory::BasicColorFactory;
use crate::org::allbinary::graphics::displayable::DisplayInfoSingleton::DisplayInfoSingleton;
use crate::org::allbinary::logic::ABSystemWrapper::ABSystemWrapper;
use crate::org::allbinary::logic::math::PrimitiveIntUtil::PrimitiveIntUtil;
use super::SpecialAnimation::SpecialAnimation;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct TitleAnimation {
    pub base: SpecialAnimation,
    pub systemWrapper: Option<Rc<RefCell<ABSystemWrapper>>>,
    pub deltaX: f32,
    pub deltaY: f32,
    pub deltaZ: f32,
    pub basicColorArray: Vec<Option<Rc<RefCell<BasicColor>>>>,
    pub dxArray: Vec<i32>,
    pub dyArray: Vec<i32>,
    pub widthP: i32,
    pub animationInterfaceArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>>>,
    pub sizeP: i32,
    pub y: i32,
    pub lastFrameStartTime: i64,
    pub displayInfoSingleton: Option<Rc<RefCell<DisplayInfoSingleton>>>,
    pub CLEAR_COLOR: Option<Rc<RefCell<BasicColor>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of TitleAnimation
impl crate::java::lang::JavaCycles::JavaTrace for TitleAnimation {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.systemWrapper, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.basicColorArray, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.animationInterfaceArray, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.displayInfoSingleton, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.CLEAR_COLOR, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.systemWrapper);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.basicColorArray);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.animationInterfaceArray);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.displayInfoSingleton);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.CLEAR_COLOR);
    }
}

impl crate::org::allbinary::animation::special::SpecialAnimationInterface::SpecialAnimationInterface for TitleAnimation {
    fn setLastFrame(&mut self) { Self::setLastFrame(self) }
    fn isComplete(&mut self) -> bool { Self::isComplete(self) }
}
impl crate::org::allbinary::animation::AnimationInterface::AnimationInterface for TitleAnimation {
    fn nextFrame(&mut self) { Self::nextFrame(self) }
    fn paintThreedXYZ(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, p2: i32, p3: i32, p4: i32) { crate::org::allbinary::animation::Animation::Animation::paintThreedXYZ(crate::org::allbinary::animation::Animation::AnimationDyn::as_Animation_mut(self), p1, p2, p3, p4) }
}
impl crate::org::allbinary::animation::IndexedAnimationInterface::IndexedAnimationInterface for TitleAnimation {
    fn reset(&mut self) { Self::reset(self) }
    fn setFrame(&mut self, mut frame: i32) { Self::setFrame(self, frame) }
    fn getFrame(&mut self) -> i32 { Self::getFrame(self) }
}
impl crate::org::allbinary::animation::SequenceInterface::SequenceInterface for TitleAnimation {
    fn setSequence(&mut self, mut sequence: Vec<i32>) { Self::setSequence(self, sequence) }
    fn getSequence(&mut self) -> Vec<i32> { Self::getSequence(self) }
}
impl crate::org::allbinary::animation::SequentialAnimationInterface::SequentialAnimationInterface for TitleAnimation {
    fn getSize(&mut self) -> i32 { Self::getSize(self) }
    fn previousFrame(&mut self) { Self::previousFrame(self) }
}
impl crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface for TitleAnimation {
    fn paintXY(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut ax: i32, mut ay: i32) { Self::paintXY(self, graphics, ax, ay) }
}

impl TitleAnimation {
    

    pub fn createAnimation(mut animationInterfaceArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>>>, mut basicColorArray: Vec<Option<Rc<RefCell<BasicColor>>>>, mut dxArray: Vec<i32>, mut dyArray: Vec<i32>, mut y: i32, mut width: i32) -> Option<Rc<RefCell<dyn TitleAnimationDyn>>> {
        return TitleAnimation::new(animationInterfaceArray.clone(), basicColorArray.clone(), dxArray.clone(), dyArray.clone(), y.clone(), width.clone(), IndexedAnimationBehavior::new(1, 250_i64.clone()).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehavior::AnimationBehaviorDyn>>)).map(|reference| reference as Rc<RefCell<dyn TitleAnimationDyn>>);
    }
    

    pub fn new_struct(mut animationInterfaceArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>>>, mut basicColorArray: Vec<Option<Rc<RefCell<BasicColor>>>>, mut dxArray: Vec<i32>, mut dyArray: Vec<i32>, mut y: i32, mut width: i32, mut animationBehavior: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehavior::AnimationBehaviorDyn>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(animationInterfaceArray, basicColorArray, dxArray, dyArray, y, width, animationBehavior);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut animationInterfaceArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>>>, mut basicColorArray: Vec<Option<Rc<RefCell<BasicColor>>>>, mut dxArray: Vec<i32>, mut dyArray: Vec<i32>, mut y: i32, mut width: i32, mut animationBehavior: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehavior::AnimationBehaviorDyn>>>) {
        let this: &mut Self = self;
    this.base = SpecialAnimation::new_struct(animationBehavior.clone());
        this.systemWrapper = ABSystemWrapper::getInstance();
        this.displayInfoSingleton = DisplayInfoSingleton::getInstance();
        this.CLEAR_COLOR = ({ let java_field = jcall!(BasicColorFactory::getInstance()).CLEAR_COLOR.clone(); java_field }).clone();
        // super(...) is in the struct literal above
        this.lastFrameStartTime = { let java_value = (jcall!(this.systemWrapper).currentTimeMillis()).clone(); java_value };
        this.animationInterfaceArray = animationInterfaceArray.clone();
        this.sizeP = { let java_value = ((this.animationInterfaceArray.len() as i32)).clone(); java_value }.clone();
        this.basicColorArray = basicColorArray.clone();
        this.dxArray = dxArray.clone();
        this.dyArray = dyArray.clone();
        this.y = y.clone();
        this.widthP = width.clone();
        { let java_arguments = (); crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::reset(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::special::TitleAnimation::TitleAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this)) };
    }

    pub fn new(mut animationInterfaceArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>>>, mut basicColorArray: Vec<Option<Rc<RefCell<BasicColor>>>>, mut dxArray: Vec<i32>, mut dyArray: Vec<i32>, mut y: i32, mut width: i32, mut animationBehavior: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehavior::AnimationBehaviorDyn>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(animationInterfaceArray, basicColorArray, dxArray, dyArray, y, width, animationBehavior);
        this
    }
    

    pub fn nextFrame(&mut self) {
        let mut currentTime: i64 = jcall!(self.systemWrapper).currentTimeMillis();
        let mut totalTimeElapsed: i64 = currentTime - self.lastFrameStartTime;
        let mut indexedAnimationBehavior: Option<Rc<RefCell<IndexedAnimationBehavior>>> = ({ let java_arguments = (); crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::getAnimationBehavior(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::special::TitleAnimation::TitleAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<IndexedAnimationBehavior>() }, "ClassCastException: not a IndexedAnimationBehavior"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<IndexedAnimationBehavior>) } });
        if totalTimeElapsed > ({ let java_field = jcall!(indexedAnimationBehavior).frameDelayTime.clone(); java_field }) {
            { let java_arguments = (); crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::previousFrame(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::special::TitleAnimation::TitleAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
            self.lastFrameStartTime = currentTime.clone();
        }
        if { let java_arguments = (); crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::getFrame(jcall!(self.animationInterfaceArray[(0) as usize])) } == 0 {
            jcall!(indexedAnimationBehavior).loopIndex += 1;
        }
    }
    

    pub fn isComplete(&mut self) -> bool {
        let mut indexedAnimationBehavior: Option<Rc<RefCell<IndexedAnimationBehavior>>> = ({ let java_arguments = (); crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::getAnimationBehavior(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::special::TitleAnimation::TitleAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<IndexedAnimationBehavior>() }, "ClassCastException: not a IndexedAnimationBehavior"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<IndexedAnimationBehavior>) } });
        if ({ let java_field = jcall!(indexedAnimationBehavior).loopTotal.clone(); java_field }) == -1 || ({ let java_field = jcall!(indexedAnimationBehavior).loopIndex.clone(); java_field }) < ({ let java_field = jcall!(indexedAnimationBehavior).loopTotal.clone(); java_field }) || { let java_arguments = (); crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::getFrame(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::special::TitleAnimation::TitleAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } != 0 {
            return false;
        } else {
            return true;
        }
    }
    

    pub fn setSequence(&mut self, mut sequence: Vec<i32>) {
    }
    

    pub fn getSequence(&mut self) -> Vec<i32> {
        return PrimitiveIntUtil::getArrayInstance();
    }
    

    pub fn getSize(&mut self) -> i32 {
        return { let java_arguments = (); crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::getSize(jcall!(self.animationInterfaceArray[(0) as usize])) };
    }
    

    pub fn getFrame(&mut self) -> i32 {
        return { let java_arguments = (); crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::getFrame(jcall!(self.animationInterfaceArray[(0) as usize])) };
    }
    

    pub fn setFrame(&mut self, mut frame: i32) {
        for index in (0..self.sizeP) {
            { let java_arguments = (frame.clone(),); crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::setFrame(jcall!(self.animationInterfaceArray[(index) as usize]), java_arguments.0) };
        }
    }
    

    pub fn setLastFrame(&mut self) {
        { let java_arguments = ({ let java_arguments = (); crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::getSize(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::special::TitleAnimation::TitleAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } - 1,); crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::setFrame(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::special::TitleAnimation::TitleAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
    }
    

    pub fn reset(&mut self) {
        { let java_arguments = (); crate::org::allbinary::animation::special::SpecialAnimation::SpecialAnimationDyn::setLastFrame(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::special::TitleAnimation::TitleAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        let mut indexedAnimationBehavior: Option<Rc<RefCell<IndexedAnimationBehavior>>> = (({ let java_arguments = (); crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::getAnimationBehavior(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::special::TitleAnimation::TitleAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<IndexedAnimationBehavior>() }, "ClassCastException: not a IndexedAnimationBehavior"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<IndexedAnimationBehavior>) } }));
        { let java_arguments = (); crate::org::allbinary::animation::AnimationBehavior::AnimationBehaviorDyn::reset(jcall!(indexedAnimationBehavior)) };
    }
    

    pub fn previousFrame(&mut self) {
        for index in (0..self.sizeP) {
            { let java_arguments = (); crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::previousFrame(jcall!(self.animationInterfaceArray[(index) as usize])) };
        }
    }
    

    pub fn paintFrameXY(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut frame: i32, mut x: i32, mut y: i32) {
        { let java_arguments = (frame.clone(),); crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::setFrame(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::special::TitleAnimation::TitleAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        { let java_arguments = (graphics.clone(), x.clone(), y.clone(),); crate::org::allbinary::animation::Animation::AnimationDyn::paintXY(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::special::TitleAnimation::TitleAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1, java_arguments.2) };
    }
    

    pub fn paintXY(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut ax: i32, mut ay: i32) {
        let mut x: i32 = 0;
        if self.widthP != i32::MIN {
            x = { let java_value = (((jcall!(self.displayInfoSingleton).getLastWidth() - self.widthP) / 2)).clone(); java_value };
        }
        let mut deltaX: i32 = 0;
        let mut deltaY: i32 = 0;
        for index in (0..self.sizeP) {
            deltaX = self.dxArray[(index) as usize] + x;
            deltaY = self.dyArray[(index) as usize] + self.y;
            if !match (&self.basicColorArray[(index) as usize], &self.CLEAR_COLOR) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                jcall!(self.basicSetColorUtil).setBasicColorP(graphics.clone(), self.basicColorArray[(index) as usize].clone());
            }
            { let java_arguments = (graphics.clone(), deltaX.clone(), deltaY.clone(),); crate::org::allbinary::animation::Animation::AnimationDyn::paintXY(jcall!(self.animationInterfaceArray[(index) as usize]), java_arguments.0, java_arguments.1, java_arguments.2) };
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::special::SpecialAnimationInterface::SpecialAnimationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::special::SpecialAnimationInterface::SpecialAnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::AnimationInterface::AnimationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::AnimationInterface::AnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimationInterface::IndexedAnimationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimationInterface::IndexedAnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::SequenceInterface::SequenceInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::SequenceInterface::SequenceInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::SequentialAnimationInterface::SequentialAnimationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::SequentialAnimationInterface::SequentialAnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " TitleAnimation SpecialAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::special::TitleAnimation::TitleAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::special::TitleAnimation::TitleAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::special::SpecialAnimation::SpecialAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::special::SpecialAnimation::SpecialAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " TitleAnimation SpecialAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::special::SpecialAnimation::SpecialAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::special::SpecialAnimation::SpecialAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " TitleAnimation SpecialAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " TitleAnimation SpecialAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: SpecialAnimation::default_struct(),
            systemWrapper: None,
            deltaX: 0.0_f32,
            deltaY: 0.0_f32,
            deltaZ: 0.0_f32,
            basicColorArray: Vec::new(),
            dxArray: Vec::new(),
            dyArray: Vec::new(),
            widthP: 0,
            animationInterfaceArray: Vec::new(),
            sizeP: 0,
            y: 0,
            lastFrameStartTime: 0_i64,
            displayInfoSingleton: None,
            CLEAR_COLOR: None,
        }
    }
}
impl std::ops::Deref for TitleAnimation {
    type Target = SpecialAnimation;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for TitleAnimation {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait TitleAnimationDyn: crate::org::allbinary::animation::special::SpecialAnimation::SpecialAnimationDyn {
    fn as_TitleAnimation(&self) -> &TitleAnimation;
    fn as_TitleAnimation_mut(&mut self) -> &mut TitleAnimation;
    fn paintFrameXY(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut frame: i32, mut x: i32, mut y: i32) { TitleAnimation::paintFrameXY(self.as_TitleAnimation_mut(), graphics, frame, x, y) }
}
impl TitleAnimationDyn for TitleAnimation {
    fn as_TitleAnimation(&self) -> &TitleAnimation { self }
    fn as_TitleAnimation_mut(&mut self) -> &mut TitleAnimation { self }
}

impl crate::org::allbinary::animation::special::SpecialAnimation::SpecialAnimationDyn for TitleAnimation {
    fn as_SpecialAnimation(&self) -> &crate::org::allbinary::animation::special::SpecialAnimation::SpecialAnimation { &self.base }
    fn as_SpecialAnimation_mut(&mut self) -> &mut crate::org::allbinary::animation::special::SpecialAnimation::SpecialAnimation { &mut self.base }
    fn setLastFrame(&mut self) { Self::setLastFrame(self) }
    fn isComplete(&mut self) -> bool { Self::isComplete(self) }
}
impl crate::org::allbinary::animation::Animation::AnimationDyn for TitleAnimation {
    fn as_Animation(&self) -> &crate::org::allbinary::animation::Animation::Animation { &self.base.base.base }
    fn as_Animation_mut(&mut self) -> &mut crate::org::allbinary::animation::Animation::Animation { &mut self.base.base.base }
    fn nextFrame(&mut self) { Self::nextFrame(self) }
    fn paintXY(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut ax: i32, mut ay: i32) { Self::paintXY(self, graphics, ax, ay) }
}
impl crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn for TitleAnimation {
    fn as_IndexedAnimation(&self) -> &crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation { &self.base.base }
    fn as_IndexedAnimation_mut(&mut self) -> &mut crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation { &mut self.base.base }
    fn reset(&mut self) { Self::reset(self) }
    fn setFrame(&mut self, mut frame: i32) { Self::setFrame(self, frame) }
    fn getFrame(&mut self) -> i32 { Self::getFrame(self) }
    fn getSize(&mut self) -> i32 { Self::getSize(self) }
    fn previousFrame(&mut self) { Self::previousFrame(self) }
    fn setSequence(&mut self, mut sequence: Vec<i32>) { Self::setSequence(self, sequence) }
    fn getSequence(&mut self) -> Vec<i32> { Self::getSequence(self) }
}
impl crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface for TitleAnimation {
    fn set(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::khronos::opengles::GL::GL>>>) { crate::org::allbinary::animation::Animation::Animation::set(crate::org::allbinary::animation::Animation::AnimationDyn::as_Animation_mut(self), p1) }
}


