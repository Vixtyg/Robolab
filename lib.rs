use robolab_bot_base::RlPlanet;
use robolab_bot_base::planet::{Direction, Node, OutgoingPaths, PlanetTrait, ShortestPath, Weight};
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::HashMap;
#[allow(unused_imports)]
use tracing::{debug, error, info, instrument, trace, warn};

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, RlPlanet)]
pub struct Planet {
    pub paths: HashMap<Node, OutgoingPaths>,
    //we use this in the shortest distance function
    pub pathNetwork: HashMap<Node, OutgoingPaths>,
    pub pathExploration: HashMap<Node, HashMap<Direction, ((Node, Direction, Weight), bool)>>,
    pub shortestWeightToCurrentTarget: Option<i32>,
}

impl PlanetTrait for Planet {
    fn add_path(&mut self, start: (Node, Direction), target: (Node, Direction), weight: Weight) {
        if self.paths.get(&start.0).is_some() == true {
            let mut innerPoint = self.paths.get_mut(&start.0).unwrap();
            innerPoint.insert(start.1, (target.0, target.1, weight));
        } else {
            let mut OutGoing = HashMap::new();
            OutGoing.insert(start.1, (target.0, target.1, weight));
            self.paths.insert(start.0, OutGoing.clone());
        }

        //adding to path network
        if self.pathNetwork.get(&start.0).is_some() == true {
            let mut innerPoint = self.pathNetwork.get_mut(&start.0).unwrap();

            innerPoint.insert(start.1, (target.0, target.1, weight));
        } else {
            let mut OutGoing = HashMap::new();
            OutGoing.insert(start.1, (target.0, target.1, weight));
            self.pathNetwork.insert(start.0, OutGoing.clone());
        }

        //adding backwards paths to network (for easy access)
        if self.pathNetwork.get(&target.0).is_some() == true {
            let mut outerPoint = self.pathNetwork.get_mut(&target.0).unwrap();
            outerPoint.insert(target.1, (start.0, start.1, weight));
        } else {
            let mut OutGoing = HashMap::new();
            OutGoing.insert(target.1, (start.0, start.1, weight));
            self.pathNetwork.insert(target.0, OutGoing);
        }

        //pathExploratiuon
        if self.pathExploration.get(&start.0).is_some() == true {
            let mut innerPoint = self.pathExploration.get_mut(&start.0).unwrap();

            innerPoint.insert(start.1, ((target.0, target.1, weight), false));
        } else {
            let mut OutGoing = HashMap::new();
            OutGoing.insert(start.1, ((target.0, target.1, weight), false));
            self.pathExploration.insert(start.0, OutGoing.clone());
        }

        //adding backwards paths to network (for easy access)
        if self.pathExploration.get(&target.0).is_some() == true {
            let mut outerPoint = self.pathExploration.get_mut(&target.0).unwrap();
            outerPoint.insert(target.1, ((start.0, start.1, weight), false));
        } else {
            let mut OutGoing = HashMap::new();
            OutGoing.insert(target.1, ((start.0, start.1, weight), false));
            self.pathExploration.insert(target.0, OutGoing);
        }
    }

    fn get_paths(&self) -> HashMap<Node, OutgoingPaths> {
        self.paths.clone()
    }

    fn shortest_path(&self, start: Node, target: Node) -> Option<ShortestPath> {
    self.Djikstra(start, target).0
        //Some(finalPath)
    }
}

impl Planet {
     pub fn Djikstra(&self, start: Node, target: Node) -> (Option<ShortestPath>,i32) {
        let mut shortestPathsGlobal: Vec<Vec<((i32, i32), i32)>> = vec![];
        let mut outGoingPaths: HashMap<Node, OutgoingPaths>;
        let mut appendedVec: Vec<((i32, i32), Direction)> = Vec::new();
        let mut heapPaths: BinaryHeap<(i32, Vec<((i32, i32), i32)>)> = BinaryHeap::new();
        let mut dist = Vec::new();
        let mut analoguePath = self.pathExploration.clone();
        if let Some(OuterPaths) = analoguePath.get(&start) {
            let mut pointsOfInterest = OuterPaths
                .iter()
                .map(|(inner)| {
                    (
                        Reverse(inner.1.0.2),
                        (inner.1.0.0, 110),
                        (vec![(start, *inner.0 as i32)]),
                        (false),
                    )
                })
                .collect::<BinaryHeap<_>>();
            //change to all true
            while pointsOfInterest.len() != 0 {
                let mut currentPoint = pointsOfInterest.pop().unwrap();
                if currentPoint.1.0 != target
                    && let Some(branchingPath) = analoguePath.get_mut(&currentPoint.1.0)
                {
                    let mut shortestPaths = branchingPath
                        .into_iter()
                        .enumerate()
                        .map(|(z, inner)| {
                            if inner.1.1 == false {
                                if currentPoint.1.0 != target {
                                    if currentPoint.1.0 != inner.1.0.0 {
                                        let mut appendedVec: Vec<((i32, i32), i32)> =
                                            currentPoint.2.clone();
                                        let mut vecLength = appendedVec.clone().len();

                                        appendedVec.push((currentPoint.1.0, (inner.1.1 as i32)));
                                        appendedVec[vecLength].1 = *inner.0 as i32;
                                        shortestPathsGlobal.push(appendedVec.clone());
                                        inner.1.1 = true;
                                        dist.push(inner.1.0.2 + currentPoint.0.0);
                                        pointsOfInterest.push((
                                            Reverse(inner.1.0.2 + currentPoint.0.0),
                                            (inner.1.0.0, *inner.0 as i32),
                                            appendedVec,
                                            false,
                                        ));
                                    }
                                } else {
                                    println!("bb {currentPoint:?}");
                                    let distLength = dist.clone().len();
                                    let mut allShortestPaths = Vec::new();
                                    allShortestPaths
                                        .push(shortestPathsGlobal.last().unwrap().clone());
                                    let lengthOfPathArray = allShortestPaths.clone().len() - 1;
                                    allShortestPaths[lengthOfPathArray].push((target, 0));
                                    println!(
                                        "A Destination has been reached! {:?}, {:?}",
                                        dist,
                                        allShortestPaths.last().unwrap()
                                    );
                                }
                            }
                            appendedVec.clone()
                        })
                        .collect::<Vec<_>>();
                } else {
                    heapPaths.push((currentPoint.0.0, currentPoint.2));
                    let mut allShortestPaths = Vec::new();
                    //zu sich selbsts

                    if allShortestPaths.last().is_some(){

                    allShortestPaths.push(shortestPathsGlobal.last().unwrap().clone());

                    let lengthOfPathArray = allShortestPaths.clone().len() - 1;
                    let lengthOfDistArray = allShortestPaths[lengthOfPathArray].clone().len() - 1;
                    allShortestPaths[lengthOfPathArray].push((target, -1));
                    allShortestPaths[lengthOfPathArray][lengthOfDistArray].1 = currentPoint.1.1;
                    let distLength = dist.clone().len();
                    }
                }
            }
        }
        match  heapPaths.pop(){
            Some(collectionOfShortestPaths)=>{
                (Some(collectionOfShortestPaths
                .1
                .into_iter()
                .map(|inner| {
                    let newDirection = match inner.1 {
                        0 => Direction::North,
                        90 => Direction::East,
                        180 => Direction::South,
                        270 => Direction::West,
                        _ => Direction::South,
                    };
                    (inner.0, newDirection)
                })
                .collect::<Vec<((i32, i32), Direction)>>()),collectionOfShortestPaths.0)
            }
            None=>{
                (None,0)
            }
        }    
        //Some(finalPath)
    }
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            paths: HashMap::new(),
            pathNetwork: HashMap::new(),
            pathExploration: HashMap::new(),
            shortestWeightToCurrentTarget: None,
        }
    }
} 

//