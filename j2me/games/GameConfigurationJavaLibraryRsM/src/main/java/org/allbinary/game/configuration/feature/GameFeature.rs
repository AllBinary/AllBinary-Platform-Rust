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
// package org.allbinary.game.configuration.feature
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use super::Feature::Feature;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct GameFeature {
    pub base: Feature,
}


impl GameFeature {
    

    pub fn new_struct(mut name: String) -> Self {
        let mut this = Self {
            base: Feature::new_struct(name.clone()),
        };
        // super(...) is in the struct literal above
        this
    }

    pub fn new(mut name: String) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(name))))
    }
}
impl std::ops::Deref for GameFeature {
    type Target = Feature;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for GameFeature {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait GameFeatureDyn: crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn {
    fn as_GameFeature(&self) -> &GameFeature;
    fn as_GameFeature_mut(&mut self) -> &mut GameFeature;
}
impl GameFeatureDyn for GameFeature {
    fn as_GameFeature(&self) -> &GameFeature { self }
    fn as_GameFeature_mut(&mut self) -> &mut GameFeature { self }
}

impl crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn for GameFeature {
    fn as_Feature(&self) -> &crate::org::allbinary::game::configuration::feature::Feature::Feature { &self.base }
    fn as_Feature_mut(&mut self) -> &mut crate::org::allbinary::game::configuration::feature::Feature::Feature { &mut self.base }
}


