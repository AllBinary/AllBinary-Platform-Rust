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
// package org.allbinary.animation.compound
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::khronos::opengles::GL::GL;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::animation::Animation::Animation;
use crate::org::allbinary::animation::AnimationBehavior::AnimationBehavior;
use crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation;
use crate::org::allbinary::logic::math::PrimitiveIntUtil::PrimitiveIntUtil;
use crate::org::allbinary::util::CircularIndexUtil::CircularIndexUtil;
use crate::java::lang::Exception::*;
use super::CompoundAnimationInterface::CompoundAnimationInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct CompoundIndexedAnimation {
    pub base: IndexedAnimation,
    pub circularIndexUtil: Option<Rc<RefCell<CircularIndexUtil>>>,
    pub animationInterfaceArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of CompoundIndexedAnimation
impl crate::java::lang::JavaCycles::JavaTrace for CompoundIndexedAnimation {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.circularIndexUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.animationInterfaceArray, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.circularIndexUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.animationInterfaceArray);
    }
}

impl CompoundAnimationInterface for CompoundIndexedAnimation {
    fn nextAnimation(&mut self) { Self::nextAnimation(self) }
    fn previousAnimation(&mut self) { Self::previousAnimation(self) }
    fn setAnimation(&mut self, mut index: i32) { Self::setAnimation(self, index) }
    fn getCurrentAnimation(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>> { Self::getCurrentAnimation(self) }
}
impl crate::org::allbinary::animation::AnimationInterface::AnimationInterface for CompoundIndexedAnimation {
    fn nextFrame(&mut self) { Self::nextFrame(self) }
    fn paintThreedXYZ(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32, mut z: i32) { Self::paintThreedXYZ(self, graphics, x, y, z) }
}
impl crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface for CompoundIndexedAnimation {
    fn paintXY(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) { Self::paintXY(self, graphics, x, y) }
}
impl crate::org::allbinary::animation::IndexedAnimationInterface::IndexedAnimationInterface for CompoundIndexedAnimation {
    fn reset(&mut self) { crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation::reset(crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::as_IndexedAnimation_mut(self)) }
    fn setFrame(&mut self, mut index: i32) { Self::setFrame(self, index) }
    fn getFrame(&mut self) -> i32 { Self::getFrame(self) }
}
impl crate::org::allbinary::animation::SequenceInterface::SequenceInterface for CompoundIndexedAnimation {
    fn setSequence(&mut self, mut sequence: Vec<i32>) { Self::setSequence(self, sequence) }
    fn getSequence(&mut self) -> Vec<i32> { Self::getSequence(self) }
}
impl crate::org::allbinary::animation::SequentialAnimationInterface::SequentialAnimationInterface for CompoundIndexedAnimation {
    fn getSize(&mut self) -> i32 { Self::getSize(self) }
    fn previousFrame(&mut self) { Self::previousFrame(self) }
}

impl CompoundIndexedAnimation {
    

    pub fn new_struct(mut animationInterfaceArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>>, mut animationBehavior: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehavior::AnimationBehaviorDyn>>>) -> Self {
        let mut this = Self {
            base: IndexedAnimation::new_struct(animationBehavior.clone()),
            circularIndexUtil: None,
            animationInterfaceArray: Vec::new(),
        };
        // super(...) is in the struct literal above
        this.animationInterfaceArray = animationInterfaceArray.clone();
        this.circularIndexUtil = { let java_value = (CircularIndexUtil::createInstance((this.animationInterfaceArray.len() as i32).clone())).clone(); java_value };
        this
    }

    pub fn new(mut animationInterfaceArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>>, mut animationBehavior: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehavior::AnimationBehaviorDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(animationInterfaceArray, animationBehavior)))))
    }
    

    pub fn setFrame(&mut self, mut index: i32) {
        let mut indexedAnimation: Option<Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>> = (self.animationInterfaceArray[(jcall!(self.circularIndexUtil).getIndex()) as usize]).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
        { let java_arguments = (index.clone(),); crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::setFrame(jcall!(indexedAnimation), java_arguments.0) };
    }
    

    pub fn getFrame(&mut self) -> i32 {
        let mut indexedAnimation: Option<Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>> = (self.animationInterfaceArray[(jcall!(self.circularIndexUtil).getIndex()) as usize]).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
        return { let java_arguments = (); crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::getFrame(jcall!(indexedAnimation)) };
    }
    

    pub fn getSize(&mut self) -> i32 {
        let mut indexedAnimation: Option<Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>> = (self.animationInterfaceArray[(jcall!(self.circularIndexUtil).getIndex()) as usize]).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
        return { let java_arguments = (); crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::getSize(jcall!(indexedAnimation)) };
    }
    

    pub fn previousFrame(&mut self) {
        let mut indexedAnimation: Option<Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>> = (self.animationInterfaceArray[(jcall!(self.circularIndexUtil).getIndex()) as usize]).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
        { let java_arguments = (); crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn::previousFrame(jcall!(indexedAnimation)) };
    }
    

    pub fn setSequence(&mut self, mut sequence: Vec<i32>) {
    }
    

    pub fn getSequence(&mut self) -> Vec<i32> {
        return PrimitiveIntUtil::getArrayInstance();
    }
    

    // throws Exception
    pub fn nextFrame(&mut self) {
        { let java_arguments = (); crate::org::allbinary::animation::Animation::AnimationDyn::nextFrame(jcall!(self.animationInterfaceArray[(jcall!(self.circularIndexUtil).getIndex()) as usize])) };
    }
    

    pub fn paintXY(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) {
        { let java_arguments = (graphics.clone(), x.clone(), y.clone(),); crate::org::allbinary::animation::Animation::AnimationDyn::paintXY(jcall!(self.animationInterfaceArray[(jcall!(self.circularIndexUtil).getIndex()) as usize]), java_arguments.0, java_arguments.1, java_arguments.2) };
    }
    

    pub fn paintThreedXYZ(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32, mut z: i32) {
        { let java_arguments = (graphics.clone(), x.clone(), y.clone(), z.clone(),); crate::org::allbinary::animation::Animation::AnimationDyn::paintThreedXYZ(jcall!(self.animationInterfaceArray[(jcall!(self.circularIndexUtil).getIndex()) as usize]), java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3) };
    }
    

    pub fn getCurrentAnimation(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>> {
        return (self.animationInterfaceArray[(jcall!(self.circularIndexUtil).getIndex()) as usize]).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
    }
    

    pub fn nextAnimation(&mut self) {
        let mut frame: i32 = self.getFrame();
        jcall!(self.circularIndexUtil).next();
        self.setFrame(frame.clone());
    }
    

    pub fn previousAnimation(&mut self) {
        let mut frame: i32 = self.getFrame();
        jcall!(self.circularIndexUtil).previous();
        self.setFrame(frame.clone());
    }
    

    pub fn setAnimation(&mut self, mut index: i32) {
        let mut frame: i32 = self.getFrame();
        jcall!(self.circularIndexUtil).setIndex(index.clone());
        self.setFrame(frame.clone());
    }
    

    pub fn getAnimationInterfaceArray(&mut self) -> Vec<Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>> {
        return self.animationInterfaceArray.clone();
    }
    

    pub fn setAnimationInterfaceArray(&mut self, mut animationInterfaceArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>>) {
        self.animationInterfaceArray = animationInterfaceArray.clone();
    }
    

    // throws Exception
    pub fn set(&mut self, mut gl: Option<Rc<RefCell<dyn GL>>>) {
        {
            let mut index: i32 = (self.animationInterfaceArray.len() as i32).clone();
            while { index -= 1; index } >= 0 {
            { let java_arguments = (gl.clone(),); crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface::set(jcall!(self.animationInterfaceArray[(index) as usize]), java_arguments.0) };
            }
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn CompoundAnimationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn CompoundAnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::AnimationInterface::AnimationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::AnimationInterface::AnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimationInterface::IndexedAnimationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimationInterface::IndexedAnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::SequenceInterface::SequenceInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::SequenceInterface::SequenceInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::SequentialAnimationInterface::SequentialAnimationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::SequentialAnimationInterface::SequentialAnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::compound::CompoundAnimationInterface::CompoundAnimationInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " CompoundIndexedAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " CompoundIndexedAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " CompoundIndexedAnimation IndexedAnimation Animation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::Animation::AnimationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: IndexedAnimation::default_struct(),
            circularIndexUtil: None,
            animationInterfaceArray: Vec::new(),
        }
    }
}
impl std::ops::Deref for CompoundIndexedAnimation {
    type Target = IndexedAnimation;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for CompoundIndexedAnimation {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::animation::Animation::AnimationDyn for CompoundIndexedAnimation {
    fn as_Animation(&self) -> &crate::org::allbinary::animation::Animation::Animation { &self.base.base }
    fn as_Animation_mut(&mut self) -> &mut crate::org::allbinary::animation::Animation::Animation { &mut self.base.base }
    fn nextFrame(&mut self) { Self::nextFrame(self) }
    fn paintXY(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) { Self::paintXY(self, graphics, x, y) }
    fn paintThreedXYZ(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32, mut z: i32) { Self::paintThreedXYZ(self, graphics, x, y, z) }
}
impl crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn for CompoundIndexedAnimation {
    fn as_IndexedAnimation(&self) -> &crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation { &self.base }
    fn as_IndexedAnimation_mut(&mut self) -> &mut crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation { &mut self.base }
    fn setFrame(&mut self, mut index: i32) { Self::setFrame(self, index) }
    fn getFrame(&mut self) -> i32 { Self::getFrame(self) }
    fn getSize(&mut self) -> i32 { Self::getSize(self) }
    fn previousFrame(&mut self) { Self::previousFrame(self) }
    fn setSequence(&mut self, mut sequence: Vec<i32>) { Self::setSequence(self, sequence) }
    fn getSequence(&mut self) -> Vec<i32> { Self::getSequence(self) }
}
impl crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface for CompoundIndexedAnimation {
    fn set(&mut self, mut gl: Option<Rc<RefCell<dyn GL>>>) { Self::set(self, gl) }
}


