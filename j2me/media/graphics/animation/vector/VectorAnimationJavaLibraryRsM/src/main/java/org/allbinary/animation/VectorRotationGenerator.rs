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
use crate::org::allbinary::graphics::PointFactory::PointFactory;
use crate::org::allbinary::graphics::pipeline::BasicGraphicsPipeline::BasicGraphicsPipeline;
use crate::org::allbinary::logic::NullUtil::NullUtil;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::math::Angle::Angle;
use crate::org::allbinary::math::AngleFactory::AngleFactory;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListS::BasicArrayListS;
use crate::org::allbinary::vector::VectorInfo::VectorInfo;
use crate::java::lang::Exception::*;
use super::VectorAnimationUtil::VectorAnimationUtil;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct VectorRotationGenerator {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub vectorAnimationUtil: Option<Rc<RefCell<VectorAnimationUtil>>>,
    pub angleFactory: Option<Rc<RefCell<AngleFactory>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of VectorRotationGenerator
impl crate::java::lang::JavaCycles::JavaTrace for VectorRotationGenerator {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.vectorAnimationUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.angleFactory, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.vectorAnimationUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.angleFactory);
    }
}

pub static VectorRotationGenerator_instance: crate::JavaStatic<Option<Rc<RefCell<VectorRotationGenerator>>>> = crate::JavaStatic::new(|| VectorRotationGenerator::new());

impl VectorRotationGenerator {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<VectorRotationGenerator>>> {
        return VectorRotationGenerator_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            vectorAnimationUtil: None,
            angleFactory: None,
        };
        this.logUtil = LogUtil::getInstance();
        this.vectorAnimationUtil = VectorAnimationUtil::getInstance();
        this.angleFactory = AngleFactory::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    // Java overloaded method: Rust needs a different name
    pub fn getInstance1(&mut self, mut vectorRotationInfo: Option<Rc<RefCell<VectorInfo>>>) -> Vec<Vec<Vec<i32>>> {
        return { let java_arguments = ({ let java_argument = jcall!(vectorRotationInfo).getWidth(); java_argument }, { let java_argument = jcall!(vectorRotationInfo).getHeight(); java_argument }, { let java_argument = jcall!(vectorRotationInfo).getPoints(); java_argument }, { let java_argument = jcall!(vectorRotationInfo).getTotalFrames(); java_argument },); self.getInstanceFrames(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3) };
    }
    

    pub fn getInstanceFrames(&mut self, mut width: i32, mut height: i32, mut points: Vec<Vec<i32>>, mut frames: i32) -> Vec<Vec<Vec<i32>>> {
        let java_try_result = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut totalAngle: i16 = ({ let java_field = jcall!(self.angleFactory).TOTAL_ANGLE.clone(); java_field }).clone();
            let mut angleIncrement: i32 = ((totalAngle) as i32) / frames;
            let mut pointsBasicArrayList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = BasicArrayListS::new(((totalAngle) as i32) / angleIncrement).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
            let mut pointBasicArrayList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = BasicArrayListS::new((points.len() as i32).clone()).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
            let mut pointFactory: Option<Rc<RefCell<PointFactory>>> = PointFactory::getInstance();
            let mut size: i32 = (points.len() as i32).clone();
            for index in (0..size) {
                jcall!(pointBasicArrayList).add(crate::java::lang::JavaSelf::java_box_reference(jcall!(pointFactory).createXY(points[(index) as usize][(0) as usize].clone(), points[(index) as usize][(1) as usize].clone())));
            }
            let mut index: i32 = 0;
            while index < ((totalAngle) as i32) {
                jcall!(pointsBasicArrayList).add({ let java_argument = crate::java::lang::JavaSelf::java_box_reference({ let java_arguments = (width.clone(), height.clone(), pointBasicArrayList.clone(), { let java_argument = crate::org::allbinary::math::AngleFactory::AngleFactory::getAtOnReference((self.angleFactory).clone(), index.clone()); java_argument },); self.getListAtAngle(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3) }); java_argument });
                index += angleIncrement.clone();
            }
            let mut newPoints: Vec<Vec<Vec<i32>>> = { let java_receiver = self.vectorAnimationUtil.clone(); let java_arguments = (pointsBasicArrayList.clone(), jcall!(pointBasicArrayList).size(),); let java_result = jcall!(java_receiver).toAnimationArrayFromListOfPointListWithPointsPerFrame(java_arguments.0, java_arguments.1); java_result };
            return Some(newPoints.clone());
        })) {
            Ok(java_return) => java_return,
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
            jcall!(self.logUtil).put(({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).GET_INSTANCE.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            return ({ let java_field = jcall!(NullUtil::getInstance()).NULL_INT_ARRAY_ARRAY_ARRAY.clone(); java_field }).clone();
            None
            }
        };if let Some(java_return) = java_try_result { return java_return; }unreachable!("try statement")
    }
    

    // throws Exception
    pub fn getListAtAngle(&mut self, mut width: i32, mut height: i32, mut pointBasicArrayList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>, mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> {
        let mut graphicsPipe: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::pipeline::BasicGraphicsPipeline::BasicGraphicsPipelineDyn>>> = BasicGraphicsPipeline::new(pointBasicArrayList.clone()).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::pipeline::BasicGraphicsPipeline::BasicGraphicsPipelineDyn>>);
        jcall!(graphicsPipe).createMatrix();
        jcall!(graphicsPipe).translate(-(width >> 1), -(height >> 1));
        jcall!(graphicsPipe).rotateToAngle(angle.clone());
        jcall!(graphicsPipe).translate((width >> 1).clone(), (height >> 1).clone());
        return jcall!(graphicsPipe).getMatrix();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " VectorRotationGenerator ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            vectorAnimationUtil: None,
            angleFactory: None,
        }
    }
}

