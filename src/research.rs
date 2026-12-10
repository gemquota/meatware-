//! Field-first research primitives for milestones 006–009.
use crate::{ScalarField, Error};

#[derive(Clone, Debug, PartialEq)]
pub struct FieldCheckpoint { width:usize, height:usize, values:Vec<f64>, pub step:u64 }
impl FieldCheckpoint {
    pub fn capture(field:&ScalarField,step:u64)->Self{let (width,height)=field.dimensions();let mut values=Vec::with_capacity(width*height);for y in 0..height{for x in 0..width{values.push(field.get(x,y).expect("bounded checkpoint coordinate"));}}Self{width,height,values,step}}
    pub fn restore(&self)->Result<ScalarField,Error>{let mut field=ScalarField::new(self.width,self.height,0.0)?;for (i,value) in self.values.iter().enumerate(){field.set(i%self.width,i/self.width,*value)?;}Ok(field)}
    pub fn dimensions(&self)->(usize,usize){(self.width,self.height)}
    pub fn values(&self)->&[f64]{&self.values}
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum EdgeMode { Periodic, Reflective }
pub fn diffuse_with_edges(field:&mut ScalarField,diffusion:f64,dt:f64,edges:EdgeMode)->Result<(),Error>{
    if !diffusion.is_finite()||!dt.is_finite()||diffusion<0.0||dt<0.0||diffusion*dt>0.25{return Err(Error::InvalidDiffusion)}
    let (w,h)=field.dimensions();let mut next=field.clone();let a=diffusion*dt;
    let sample=|x:isize,y:isize|->Result<f64,Error>{
        let map=|v:isize,n:usize|->usize{match edges{EdgeMode::Periodic=>v.rem_euclid(n as isize) as usize,EdgeMode::Reflective=>v.clamp(0,n as isize-1) as usize}};
        field.get(map(x,w),map(y,h))
    };
    for y in 0..h{for x in 0..w{let c=field.get(x,y)?;let lap=sample(x as isize-1,y as isize)?+sample(x as isize+1,y as isize)?+sample(x as isize,y as isize-1)?+sample(x as isize,y as isize+1)?-4.0*c;next.set(x,y,c+a*lap)?;}}
    *field=next;Ok(())
}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct MassAudit { pub initial:f64,pub sources:f64,pub sinks:f64,pub final_mass:f64,pub residual:f64 }
impl MassAudit {
    pub fn new(initial:f64,sources:f64,sinks:f64,final_mass:f64)->Result<Self,Error>{
        if [initial,sources,sinks,final_mass].iter().any(|v|!v.is_finite()||*v<0.0){return Err(Error::InvalidValue)}
        let residual=final_mass-(initial+sources-sinks);
        Ok(Self{initial,sources,sinks,final_mass,residual})
    }
    pub fn is_balanced(&self,tolerance:f64)->bool{tolerance.is_finite()&&tolerance>=0.0&&self.residual.abs()<=tolerance}
}

#[derive(Clone,Debug,PartialEq)]
pub struct Pattern { pub width:usize,pub height:usize,pub active:Vec<bool>,pub generation:u64 }
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum PatternError { InvalidDimensions, InvalidState }
impl Pattern {
    pub fn new(width:usize,height:usize,active:Vec<bool>)->Result<Self,PatternError>{if width==0||height==0||width.checked_mul(height)!=Some(active.len()){return Err(PatternError::InvalidDimensions)}Ok(Self{width,height,active,generation:0})}
    pub fn advance(&mut self,threshold:u8)->Result<(),PatternError>{
        if threshold==0||threshold>4{return Err(PatternError::InvalidState)}
        let mut next=self.active.clone();
        for y in 0..self.height{for x in 0..self.width{let i=y*self.width+x;if self.active[i]{continue}let mut count=0;for (dx,dy) in [(-1isize,0isize),(1,0),(0,-1),(0,1)]{let nx=(x as isize+dx).rem_euclid(self.width as isize) as usize;let ny=(y as isize+dy).rem_euclid(self.height as isize) as usize;if self.active[ny*self.width+nx]{count+=1}}if count>=threshold{next[i]=true}}}
        self.active=next;self.generation=self.generation.checked_add(1).ok_or(PatternError::InvalidState)?;Ok(())
    }
    pub fn population(&self)->usize{self.active.iter().filter(|v|**v).count()}
}


/// 010–020: integrated experiments and field-coupled emergence primitives.
#[derive(Clone,Debug,PartialEq)]
pub struct FieldExperiment { pub seed:u64,pub steps:u64,pub initial_mass:f64,pub final_mass:f64 }
impl FieldExperiment { pub fn mass_delta(&self)->Result<f64,Error>{if !self.initial_mass.is_finite()||!self.final_mass.is_finite(){return Err(Error::InvalidValue)}Ok(self.final_mass-self.initial_mass)}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct FieldDifferentiation { pub value:f64,pub threshold:f64 }
impl FieldDifferentiation { pub fn is_differentiated(&self)->bool{self.value.is_finite()&&self.threshold.is_finite()&&self.value.abs()>=self.threshold.abs()}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Coupling { pub coefficient:f64,pub rate:f64,pub min:f64,pub max:f64 }
impl Coupling { pub fn adapt(&mut self,error:f64)->Result<f64,Error>{if [self.coefficient,self.rate,self.min,self.max,error].iter().any(|v|!v.is_finite())||self.rate<0.0||self.min>self.max{return Err(Error::InvalidValue)}self.coefficient=(self.coefficient+self.rate*error).clamp(self.min,self.max);Ok(self.coefficient)}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct FieldCompetition { pub available:f64,pub pressure_a:f64,pub pressure_b:f64 }
impl FieldCompetition { pub fn partition(&self)->Result<(f64,f64),Error>{if [self.available,self.pressure_a,self.pressure_b].iter().any(|v|!v.is_finite()||*v<0.0){return Err(Error::InvalidValue)}let sum=self.pressure_a+self.pressure_b;if sum==0.0{return Ok((0.0,0.0))}Ok((self.available*self.pressure_a/sum,self.available*self.pressure_b/sum))}}
pub fn field_order_parameter(field:&ScalarField)->f64{let mean=field.mean();field.values.iter().map(|v|(v-mean).powi(2)).sum::<f64>()/field.values.len() as f64}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct MultiScaleStats { pub cells:usize,pub blocks:usize,pub mean:f64 }
impl MultiScaleStats { pub fn aggregate(values:&[f64],block:usize)->Result<Self,Error>{if values.is_empty()||block==0||values.iter().any(|v|!v.is_finite()){return Err(Error::InvalidValue)}Ok(Self{cells:values.len(),blocks:values.len().div_ceil(block),mean:values.iter().sum::<f64>()/values.len() as f64})}}
pub fn inherit_pattern(a:&Pattern,b:&Pattern,seed:u64)->Result<Pattern,PatternError>{if a.width!=b.width||a.height!=b.height{return Err(PatternError::InvalidDimensions)}let active=a.active.iter().zip(&b.active).enumerate().map(|(i,(x,y))|{let bit=seed.rotate_left((i%64) as u32).wrapping_add(i as u64)&1;if bit==0{*x}else{*y}}).collect();Pattern::new(a.width,a.height,active)}
pub fn select_pattern(population:&[Pattern],scores:&[f64],count:usize)->Result<Vec<Pattern>,Error>{if population.len()!=scores.len()||scores.iter().any(|v|!v.is_finite()){return Err(Error::InvalidValue)}let mut indices:Vec<usize>=(0..scores.len()).collect();indices.sort_by(|a,b|scores[*b].total_cmp(&scores[*a]));Ok(indices.into_iter().take(count).map(|i|population[i].clone()).collect())}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct FieldFeedback { pub baseline:f64,pub gain:f64 }
impl FieldFeedback { pub fn update(&mut self,signal:f64,target:f64)->Result<f64,Error>{if [self.baseline,self.gain,signal,target].iter().any(|v|!v.is_finite())||self.gain<0.0{return Err(Error::InvalidValue)}self.baseline=(self.baseline+self.gain*(signal-target)).max(0.0);Ok(self.baseline)}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct FieldCollective { pub count:usize,pub mean:f64,pub variance:f64 }
impl FieldCollective { pub fn measure(field:&ScalarField)->Self{let mean=field.mean();let variance=field.values.iter().map(|v|(v-mean).powi(2)).sum::<f64>()/field.values.len() as f64;Self{count:field.values.len(),mean,variance}}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct FieldBenchmark { pub samples:usize,pub mean:f64,pub minimum:f64,pub maximum:f64 }
impl FieldBenchmark { pub fn summarize(values:&[f64])->Result<Self,Error>{if values.is_empty()||values.iter().any(|v|!v.is_finite()||*v<0.0){return Err(Error::InvalidValue)}Ok(Self{samples:values.len(),mean:values.iter().sum::<f64>()/values.len() as f64,minimum:values.iter().copied().fold(f64::INFINITY,f64::min),maximum:values.iter().copied().fold(f64::NEG_INFINITY,f64::max)})}}

#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn checkpoint_round_trip_preserves_field_and_step(){let mut f=ScalarField::new(3,2,0.0).unwrap();f.set(2,1,4.5).unwrap();let c=FieldCheckpoint::capture(&f,91);let restored=c.restore().unwrap();assert_eq!(c.step,91);assert_eq!(restored.get(2,1).unwrap(),4.5);assert_eq!(c.dimensions(),(3,2));}
 #[test]fn reflective_and_periodic_edges_are_explicit_and_finite(){let mut a=ScalarField::new(3,3,0.0).unwrap();a.set(0,1,1.0).unwrap();let mut b=a.clone();diffuse_with_edges(&mut a,0.2,0.5,EdgeMode::Periodic).unwrap();diffuse_with_edges(&mut b,0.2,0.5,EdgeMode::Reflective).unwrap();assert_ne!(a.get(2,1).unwrap(),b.get(2,1).unwrap());}
 #[test]fn mass_audit_accounts_for_sources_and_sinks(){let a=MassAudit::new(10.0,4.0,3.0,11.0).unwrap();assert!(a.is_balanced(1e-12));let b=MassAudit::new(10.0,4.0,3.0,11.5).unwrap();assert!(!b.is_balanced(0.1));}
 #[test]fn pattern_propagation_is_deterministic_and_generation_counted(){let mut p=Pattern::new(5,5,{let mut v=vec![false;25];v[12]=true;v}).unwrap();p.advance(1).unwrap();assert_eq!(p.generation,1);assert_eq!(p.population(),5);let mut q=p.clone();p.advance(2).unwrap();q.advance(2).unwrap();assert_eq!(p,q);}
}


#[cfg(test)] mod milestone_010_020_tests { use super::*;
#[test] fn experiment_and_benchmark_records_validate(){let e=FieldExperiment{seed:9,steps:10,initial_mass:4.0,final_mass:5.0};assert_eq!(e.mass_delta().unwrap(),1.0);let b=FieldBenchmark::summarize(&[2.0,4.0,6.0]).unwrap();assert_eq!(b.mean,4.0);}
#[test] fn differentiation_coupling_and_competition_behave(){assert!(FieldDifferentiation{value:0.8,threshold:0.5}.is_differentiated());let mut c=Coupling{coefficient:0.5,rate:0.2,min:0.0,max:1.0};assert!((c.adapt(1.0).unwrap()-0.7).abs()<1e-12);assert_eq!(FieldCompetition{available:10.0,pressure_a:1.0,pressure_b:3.0}.partition().unwrap(),(2.5,7.5));}
#[test] fn order_multiscale_and_inheritance_are_deterministic(){let mut f=ScalarField::new(2,2,0.0).unwrap();f.set(0,0,1.0).unwrap();assert!(field_order_parameter(&f)>0.0);assert_eq!(MultiScaleStats::aggregate(&[1.0,2.0,3.0],2).unwrap().blocks,2);let a=Pattern::new(2,2,vec![true,false,true,false]).unwrap();assert_eq!(inherit_pattern(&a,&a,4).unwrap().active,a.active);}
#[test] fn selection_feedback_and_collective_metrics_are_stable(){let a=Pattern::new(1,1,vec![false]).unwrap();let b=Pattern::new(1,1,vec![true]).unwrap();assert_eq!(select_pattern(&[a.clone(),b.clone()],&[0.1,0.9],1).unwrap(),vec![b]);let mut f=FieldFeedback{baseline:1.0,gain:0.1};assert!((f.update(20.0,10.0).unwrap()-2.0).abs()<1e-12);let c=FieldCollective::measure(&ScalarField::new(2,2,3.0).unwrap());assert_eq!(c.mean,3.0);assert_eq!(c.variance,0.0);}
}
