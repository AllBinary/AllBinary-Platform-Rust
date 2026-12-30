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
// package org.allbinary.graphics.form
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::animation::Animation::Animation;
use crate::org::allbinary::animation::FeaturedAnimationInterfaceFactoryInterfaceFactory::FeaturedAnimationInterfaceFactoryInterfaceFactory;
use crate::org::allbinary::logic::system::security::licensing::LockedResources::LockedResources;
use crate::org::allbinary::logic::system::security::licensing::LockedUtil::LockedUtil;
use crate::java::lang::Exception::*;
use super::ItemPaintable::ItemPaintable;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct LockablePaintable {
    pub base: ItemPaintable,
    pub animation: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>,
    pub lockedIndex: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of LockablePaintable
impl crate::java::lang::JavaCycles::JavaTrace for LockablePaintable {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.animation, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.animation);
    }
}


impl LockablePaintable {
    

    pub fn new_struct(mut lockedIndex: i32) -> Self {
        let mut this = Self {
            base: ItemPaintable::new_struct(),
            animation: None,
            lockedIndex: 0,
        };
        this.animation = jcall!({ let receiver = jcall!(FeaturedAnimationInterfaceFactoryInterfaceFactory::getInstance()).get(({ let java_field = jcall!(LockedResources::getInstance()).LOCKED_DEMO_GAME_FEATURE_RESOURCE.clone(); java_field }).clone()); receiver }).getInstance(0);
        this.lockedIndex = lockedIndex.clone();
        this
    }

    pub fn new(mut lockedIndex: i32) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(lockedIndex)))))
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut currentIndex: i32, mut x: i32, mut y: i32) {
        if ({ let java_value = jcall!(LockedUtil::getInstance()).isLocked(); java_value }) && currentIndex >= { let java_arguments = (); crate::org::allbinary::graphics::form::LockablePaintable::LockablePaintableDyn::getLockedIndex(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::form::LockablePaintable::LockablePaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } {
            { let java_arguments = (graphics.clone(), x.clone(), y.clone(),); crate::org::allbinary::animation::Animation::AnimationDyn::paintXY(jcall!({ let java_arguments = (); crate::org::allbinary::graphics::form::LockablePaintable::LockablePaintableDyn::getAnimation(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::form::LockablePaintable::LockablePaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }), java_arguments.0, java_arguments.1, java_arguments.2) };
        }
    }
    

    pub fn getLockedIndex(&mut self) -> i32 {
        return self.lockedIndex.clone();
    }
    

    pub fn getAnimation(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>> {
        return self.animation.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " LockablePaintable ItemPaintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::LockablePaintable::LockablePaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::LockablePaintable::LockablePaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::ItemPaintable::ItemPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::ItemPaintable::ItemPaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " LockablePaintable ItemPaintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::ItemPaintable::ItemPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::ItemPaintable::ItemPaintableDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: ItemPaintable::default_struct(),
            animation: None,
            lockedIndex: 0,
        }
    }
}
impl std::ops::Deref for LockablePaintable {
    type Target = ItemPaintable;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for LockablePaintable {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait LockablePaintableDyn: crate::org::allbinary::graphics::form::ItemPaintable::ItemPaintableDyn {
    fn as_LockablePaintable(&self) -> &LockablePaintable;
    fn as_LockablePaintable_mut(&mut self) -> &mut LockablePaintable;
    fn getLockedIndex(&mut self) -> i32 { LockablePaintable::getLockedIndex(self.as_LockablePaintable_mut()) }
    fn getAnimation(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>> { LockablePaintable::getAnimation(self.as_LockablePaintable_mut()) }
}
impl LockablePaintableDyn for LockablePaintable {
    fn as_LockablePaintable(&self) -> &LockablePaintable { self }
    fn as_LockablePaintable_mut(&mut self) -> &mut LockablePaintable { self }
}

impl crate::org::allbinary::graphics::form::ItemPaintable::ItemPaintableDyn for LockablePaintable {
    fn as_ItemPaintable(&self) -> &crate::org::allbinary::graphics::form::ItemPaintable::ItemPaintable { &self.base }
    fn as_ItemPaintable_mut(&mut self) -> &mut crate::org::allbinary::graphics::form::ItemPaintable::ItemPaintable { &mut self.base }
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut currentIndex: i32, mut x: i32, mut y: i32) { Self::paint(self, graphics, currentIndex, x, y) }
}


