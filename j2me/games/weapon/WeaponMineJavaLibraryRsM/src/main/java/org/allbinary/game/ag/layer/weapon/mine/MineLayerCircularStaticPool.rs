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
// package org.allbinary.game.ag.layer.weapon.mine
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::layer::weapon::WeaponLayerCircularPool::WeaponLayerCircularPool;
use crate::org::allbinary::view::ViewPositionFactoryInterface::ViewPositionFactoryInterface;
use crate::java::lang::Exception::*;
use super::MineLayerFactory::MineLayerFactory;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct MineLayerCircularStaticPool {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of MineLayerCircularStaticPool
impl crate::java::lang::JavaCycles::JavaTrace for MineLayerCircularStaticPool {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static mut MineLayerCircularStaticPool_WEAPON_LAYER_CIRCULAR_STATIC_POOL: std::cell::LazyCell<Option<Rc<RefCell<WeaponLayerCircularPool>>>> = std::cell::LazyCell::new(|| WeaponLayerCircularPool::new());

impl MineLayerCircularStaticPool {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    // throws Exception
    pub fn init(mut viewPositionFactoryInterface: Option<Rc<RefCell<dyn ViewPositionFactoryInterface>>>) {
        MineCountedPickedUpLayerInterfaceFactory::MineCountedPickedUpLayerInterfaceFactory::init();
        jcall!(unsafe { MineLayerCircularStaticPool_WEAPON_LAYER_CIRCULAR_STATIC_POOL.clone() }).initAllBinaryLayerCircularPool(MineLayerFactory::new(viewPositionFactoryInterface.clone()).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerFactoryInterface::AllBinaryLayerFactoryInterface>>), 20);
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<WeaponLayerCircularPool>>> {
        return unsafe { MineLayerCircularStaticPool_WEAPON_LAYER_CIRCULAR_STATIC_POOL.clone() }.clone();
    }
}

